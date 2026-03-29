use rusqlite::{params, Connection};

use crate::error::Result;
use crate::models::history::TaskHistoryEntry;

pub fn insert(
    conn: &Connection,
    id: &str,
    task_id: &str,
    action: &str,
    details: Option<&str>,
    created_at: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO task_history (id, task_id, action, details, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, task_id, action, details, created_at],
    )?;
    Ok(())
}

pub fn list_by_task(conn: &Connection, task_id: &str) -> Result<Vec<TaskHistoryEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, task_id, action, details, created_at
         FROM task_history WHERE task_id = ?1 ORDER BY created_at ASC",
    )?;
    let entries = stmt
        .query_map([task_id], |row| {
            let details_str: Option<String> = row.get(3)?;
            Ok(TaskHistoryEntry {
                id: row.get(0)?,
                task_id: row.get(1)?,
                action: row.get(2)?,
                details: details_str
                    .and_then(|s| serde_json::from_str(&s).ok()),
                created_at: row.get(4)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(entries)
}

pub fn delete_latest_by_task_and_action(
    conn: &Connection,
    task_id: &str,
    action: &str,
) -> Result<()> {
    conn.execute(
        "DELETE FROM task_history WHERE id = (
            SELECT id FROM task_history
            WHERE task_id = ?1 AND action = ?2
            ORDER BY created_at DESC LIMIT 1
        )",
        params![task_id, action],
    )?;
    Ok(())
}
