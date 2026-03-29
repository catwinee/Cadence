use std::path::Path;

use rusqlite::Connection;

use crate::error::Result;
use crate::migrations;

pub fn open(db_path: &Path) -> Result<Connection> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            crate::error::AppError::Internal(format!("Failed to create DB directory: {e}"))
        })?;
    }
    let conn = Connection::open(db_path)?;
    init_connection(&conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    init_connection(&conn)?;
    Ok(conn)
}

fn init_connection(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;",
    )?;
    migrations::run_pending(conn)?;
    Ok(())
}
