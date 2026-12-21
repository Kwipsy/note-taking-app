use crate::db::open_db;

// A block as the Flutter side will see it
pub struct Block {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub position: i64,
    pub block_type: String,
    pub content: String,
    pub props: String,
}

// Small helper: turns a database error into plain text for Dart
fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

// Get all blocks inside a parent, in order. parent_id = None means top-level blocks.
pub fn list_children(parent_id: Option<i64>) -> Result<Vec<Block>, String> {
    let conn = open_db().map_err(err)?;

    let mut stmt = conn.prepare(
        "SELECT id, parent_id, position, type, content, props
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
            props: row.get(5)?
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

pub fn set_block_type(id: i64, block_type: String) -> Result<(), String> {
    let conn = open_db().map_err(err)?;

    conn.execute(
        "UPDATE blocks SET type = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        rusqlite::params![block_type, id],
    )
    .map_err(err)?;
    Ok(())
}

pub fn set_block_props(id: i64, props: String) -> Result<(), String> {
    let conn = open_db().map_err(err)?;

    conn.execute(
        "UPDATE blocks SET props = ?1, updated_at CURRENT_TIMESTAMP WHERE id = ?2", 
        rusqlite::params![props, id]
    )
    .map_err(err)?;
    Ok(())
}