use rusqlite::Connection;

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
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