use rusqlite::{params, Connection};

use crate::error::{AppError, Result};
use crate::models::group::{CreateGroupInput, TaskGroup, UpdateGroupInput};

pub fn insert(conn: &Connection, id: &str, input: &CreateGroupInput) -> Result<TaskGroup> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO task_groups (id, name, color, icon, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6)",
        params![id, input.name, input.color, input.icon, &now, &now],
    )?;
    get_by_id(conn, id)
}

pub fn get_by_id(conn: &Connection, id: &str) -> Result<TaskGroup> {
    conn.query_row(
        "SELECT id, name, color, icon, sort_order, created_at, updated_at
         FROM task_groups WHERE id = ?1",
        [id],
        |row| {
            Ok(TaskGroup {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                icon: row.get(3)?,
                sort_order: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Group '{id}' not found"))
        }
        other => AppError::Database(other),
    })
}

pub fn get_by_name(conn: &Connection, name: &str) -> Result<TaskGroup> {
    conn.query_row(
        "SELECT id, name, color, icon, sort_order, created_at, updated_at
         FROM task_groups WHERE name = ?1",
        [name],
        |row| {
            Ok(TaskGroup {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                icon: row.get(3)?,
                sort_order: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Group '{name}' not found"))
        }
        other => AppError::Database(other),
    })
}

pub fn update(conn: &Connection, id: &str, input: &UpdateGroupInput) -> Result<TaskGroup> {
    let existing = get_by_id(conn, id)?;
    let now = chrono::Utc::now().to_rfc3339();
    let name = input.name.as_deref().unwrap_or(&existing.name);
    let color = input.color.as_deref().unwrap_or(&existing.color);
    let icon = input.icon.as_deref().or(existing.icon.as_deref());

    conn.execute(
        "UPDATE task_groups SET name = ?1, color = ?2, icon = ?3, updated_at = ?4 WHERE id = ?5",
        params![name, color, icon, &now, id],
    )?;
    get_by_id(conn, id)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    let ungrouped = get_by_name(conn, "Ungrouped")?;
    if id == ungrouped.id {
        return Err(AppError::Validation(
            "Cannot delete the Ungrouped group".into(),
        ));
    }
    conn.execute(
        "UPDATE tasks SET group_id = ?1 WHERE group_id = ?2",
        params![ungrouped.id, id],
    )?;
    conn.execute("DELETE FROM task_groups WHERE id = ?1", [id])?;
    Ok(())
}

pub fn list(conn: &Connection) -> Result<Vec<TaskGroup>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, color, icon, sort_order, created_at, updated_at
         FROM task_groups ORDER BY sort_order, name",
    )?;
    let groups = stmt
        .query_map([], |row| {
            Ok(TaskGroup {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                icon: row.get(3)?,
                sort_order: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(groups)
}

pub fn find_ids_by_prefix(conn: &Connection, prefix: &str) -> Result<Vec<String>> {
    let pattern = format!("{prefix}%");
    let mut stmt = conn.prepare("SELECT id FROM task_groups WHERE id LIKE ?1")?;
    let ids = stmt
        .query_map([&pattern], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(ids)
}
