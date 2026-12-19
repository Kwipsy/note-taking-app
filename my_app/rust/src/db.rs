use rusqlite::Connection;

pub fn open_db() -> rusqlite::Result<Connection> {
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