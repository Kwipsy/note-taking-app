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