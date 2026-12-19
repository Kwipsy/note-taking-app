use rusqlite::Connection;

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
}

fn open_db() -> rusqlite::Result<Connection> {
    let conn = Connection::open("notes.db")?;

    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        
        CREATE TABLE IF NOT EXISTS blocks (
            id          INTEGER PRIMARY KEY,
            parent_id   INTEGER REFERENCES blocks(id) ON DELETE CASCADE,
            position    INTEGER NOT NULL DEFAULT 0,
            type        TEXT NOT NULL,
            content     TEXT NOT NULL,
            props       TEXT NOT NULL DEFAULT '',
            created_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at  DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        
        CREATE TABLE IF NOT EXISTS edges (
            id          INTEGER PRIMARY KEY,
            source_id   INTEGER REFERENCES blocks(id) ON DELETE CASCADE,
            target_id   INTEGER REFERENCES blocks(id) ON DELETE CASCADE,
            kind        TEXT NOT NULL,
            quantity    INTEGER NOT NULL DEFAULT 1,
            UNIQUE (source_id, target_id, kind)
        );
        "
    )?;

    Ok(conn)
}

fn add_block(conn: &Connection, kind: &str, content: &str) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO blocks (type, content) VALUES (?1, ?2)",
        rusqlite::params![kind, content]
    )?;
    Ok(conn.last_insert_rowid())
}

fn add_edge(conn: &Connection, source_id: i64, target_id: i64, kind: &str, quantity: i64) -> rusqlite::Result<i64> {
    conn.execute(
        "INSERT INTO edges (source_id, target_id, kind, quantity) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![source_id, target_id, kind, quantity]
    )?;
    Ok(conn.last_insert_rowid())
}

fn run_schema_demo() -> rusqlite::Result<String> {
    let conn = open_db()?;

    // Demo only: start from a clean slate each time
    conn.execute("DELETE FROM edges", [])?;
    conn.execute("DELETE FROM blocks", [])?;

    let sword = add_block(&conn, "goal", "Sword")?;
    let ingot = add_block(&conn, "goal", "Iron Ingot")?;
    let handle = add_block(&conn, "goal", "Handle")?;
    let ore = add_block(&conn, "goal", "Iron Ore")?;
    let wood = add_block(&conn, "goal", "Wood")?;

    add_edge(&conn, sword, ingot, "requires", 2)?;
    add_edge(&conn, sword, handle, "requires", 1)?;
    add_edge(&conn, ingot, ore, "requires", 3)?;
    add_edge(&conn, handle, wood, "requires", 2)?;
    add_edge(&conn, handle, ore, "requires", 1)?;

    let mut stmt = conn.prepare(
        "SELECT a.content, e.quantity, b.content
        FROM edges e
        JOIN blocks a ON a.id = e.source_id
        JOIN blocks b ON b.id = e.target_id
        ORDER BY e.id"
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(format!(
            "{} needs {}x {}",
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?
        ))
    })?;

    let mut lines = Vec::new();
    for r in rows {
        lines.push(r?);
    }
    Ok(lines.join("\n"))
}

#[flutter_rust_bridge::frb(sync)]
pub fn schema_demo() -> String {
    match run_schema_demo() {
        Ok(text) => text,
        Err(e) => format!("Database error: {}", e),
    }
}

fn raw_materials(conn: &Connection, block_id: i64) -> rusqlite::Result<Vec<(String, i64)>> {
    let mut stmt = conn.prepare(
        "
        
        WITH RECURSIVE needs(block_id, quantity) AS (
            SELECT ?1, 1
            UNION ALL
            SELECT e.target_id, needs.quantity * e.quantity
            FROM needs
            join edges e ON e.source_id = needs.block_id AND e.kind = 'requires'
        )
        SELECT b.content, SUM(n.quantity)
        FROM needs n
        JOIN blocks b ON b.id = n.block_id
        WHERE NOT EXISTS (
            SELECT 1 FROM edges x
            WHERE x.source_id = n.block_id AND x.kind = 'requires'
        )
        GROUP BY n.block_id
        ORDER BY b.content
        ",

    )?;

    let rows = stmt.query_map([block_id], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;

    let mut result = Vec::new();
    for r in rows {
        result.push(r?);
    }
    Ok(result)
}

fn run_raw_materials_demo() -> rusqlite::Result<String> {
    let conn = open_db()?;

    let goal_id: i64 = conn.query_row(
        "SELECT id FROM blocks WHERE content = 'Sword'",
        [],
        |row| row.get(0)
    )?;
    
    let materials = raw_materials(&conn, goal_id)?;
    let lines: Vec<String> = materials
        .iter()
        .map(|(name, qty)| format!("{}x {}", qty, name))
        .collect();

    Ok(format!("Raw materials needed for 1 Sword:\n{}", lines.join("\n")))
}

#[flutter_rust_bridge::frb(sync)]
pub fn raw_materials_demo() -> String {
    match run_raw_materials_demo() {
        Ok(text) => text,
        Err(e) => format!("Database error: {}", e),
    }
}

// A block as the Flutter side will see it
pub struct Block {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub position: i64,
    pub block_type: String,
    pub content: String,
}

// Small helper: turns a database error into plain text for Dart
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

// Get all blocks inside a parent, in order. parent_id = None means top-level blocks.
pub fn list_children(parent_id: Option<i64>) -> Result<Vec<Block>, String> {
    let conn = open_db().map_err(err)?;

    let mut stmt = conn.prepare(
        "SELECT id, parent_id, position, type, content
        FROM blocks
        WHERE parent_id IS ?1
        ORDER BY position, id"
    ).map_err(err)?;

    let rows = stmt.query_map([parent_id], |row| {
        Ok(Block {
            id: row.get(0)?,
            parent_id: row.get(1)?,
            position: row.get(2)?,
            block_type: row.get(3)?,
            content: row.get(4)?,
        })
    }).map_err(err)?;

    let mut blocks = Vec::new();
    for r in rows {
        blocks.push(r.map_err(err)?);
    }
    Ok(blocks)
}

// Insert a block at a position, pushing later siblings down by one.
// Returns the new block's id.
pub fn create_block(
    parent_id: Option<i64>,
    block_type: String,
    content: String,
    position: i64,
) -> Result<i64, String> {
    let conn = open_db().map_err(err)?;

    conn.execute(
        "UPDATE blocks SET position = position + 1
        WHERE parent_id IS ?1 AND position >= ?2",
        rusqlite::params![parent_id, position]
    )
    .map_err(err)?;

    conn.execute(
        "INSERT INTO blocks (parent_id, position, type, content)
        VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![parent_id, position, block_type, content]
    )
    .map_err(err)?;

    Ok(conn.last_insert_rowid())
}

// Change a block's text
pub fn update_block(id: i64, content: String) -> Result<(), String> {
    let conn = open_db().map_err(err)?;

    conn.execute(
        "UPDATE blocks SET content = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        rusqlite::params![content, id]
    )
    .map_err(err)?;

    Ok(())
}

// Delete a black (its children and edges are removed automatically by CASCADE)
pub fn delete_block(id: i64) -> Result<(), String> {
    let conn = open_db().map_err(err)?;

    conn.execute("DELETE FROM blocks WHERE id = ?1", [id])
        .map_err(err)?;
    Ok(())
}