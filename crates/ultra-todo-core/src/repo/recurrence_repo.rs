use rusqlite::{params, Connection};

use crate::error::Result;

pub fn insert(
    conn: &Connection,
    id: &str,
    pattern_json: &str,
    anchor_mode: &str,
    anchor_date: &str,
    created_at: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO recurrence_rules (id, pattern, anchor_mode, anchor_date, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, pattern_json, anchor_mode, anchor_date, created_at],
    )?;
    Ok(())
}

pub fn get_by_id(conn: &Connection, id: &str) -> Result<(String, String, String, String)> {
    let row = conn.query_row(
        "SELECT pattern, anchor_mode, anchor_date, created_at FROM recurrence_rules WHERE id = ?1",
        [id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        },
    )?;
    Ok(row)
}

pub struct RecurrenceTaskInfo {
    pub task_id: String,
    pub task_title: String,
    pub task_due_at: Option<String>,
    pub task_group_id: Option<String>,
    pub rule_id: String,
    pub pattern_json: String,
    pub anchor_mode: String,
    pub anchor_date: String,
}

pub fn list_recurring_tasks(conn: &Connection) -> Result<Vec<RecurrenceTaskInfo>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, t.due_at, t.group_id, r.id, r.pattern, r.anchor_mode, r.anchor_date
         FROM tasks t
         INNER JOIN recurrence_rules r ON t.recurrence_rule_id = r.id
         WHERE t.status = 'pending'",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(RecurrenceTaskInfo {
                task_id: row.get(0)?,
                task_title: row.get(1)?,
                task_due_at: row.get(2)?,
                task_group_id: row.get(3)?,
                rule_id: row.get(4)?,
                pattern_json: row.get(5)?,
                anchor_mode: row.get(6)?,
                anchor_date: row.get(7)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}
