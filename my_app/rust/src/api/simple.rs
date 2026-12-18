use rusqlite::Connection;

#[flutter_rust_bridge::frb(sync)] // Synchronous mode for simplicity of the demo
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
}

#[flutter_rust_bridge::frb(sync)]
pub fn test_database() -> String {
    match run_test() {
        Ok(count) => format!("Database works! Rows in table: {}", count),
        Err(e) => format!("Database error: {}", e),
    }
}

fn run_test() -> rusqlite::Result<i64> {
    // Connect to an in-memory SQLite database, or creates the file if it doesn't exist
    let conn = Connection::open("test.db")?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT NOT NULL)",
        [],
    )?;

    conn.execute("INSERT INTO test (name) VALUES (?1)", ["hello"])?;

    let count: i64 = conn.query_row("SELECT COUNT(*) FROM test", [], |row| row.get(0))?;
    Ok(count)
}