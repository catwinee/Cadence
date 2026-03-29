use rusqlite::{params, Connection};

use crate::error::Result;
use crate::models::history::{HistoryFilter, TaskHistoryEntry, TaskStats};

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

pub fn list_filtered(conn: &Connection, filter: &HistoryFilter) -> Result<Vec<TaskHistoryEntry>> {
    let mut sql = String::from(
        "SELECT h.id, h.task_id, h.action, h.details, h.created_at
         FROM task_history h"
    );
    let mut conditions = Vec::new();
    let mut join_tasks = false;

    if filter.group.is_some() {
        join_tasks = true;
    }

    if join_tasks {
        sql.push_str(" JOIN tasks t ON h.task_id = t.id JOIN task_groups g ON t.group_id = g.id");
    }

    if filter.task_id.is_some() {
        conditions.push("h.task_id = :task_id");
    }
    if filter.action.is_some() {
        conditions.push("h.action = :action");
    }
    if filter.from.is_some() {
        conditions.push("h.created_at >= :from_date");
    }
    if filter.to.is_some() {
        conditions.push("h.created_at <= :to_date");
    }
    if filter.group.is_some() {
        conditions.push("g.name = :group_name");
    }

    if !conditions.is_empty() {
        sql.push_str(" WHERE ");
        sql.push_str(&conditions.join(" AND "));
    }
    sql.push_str(" ORDER BY h.created_at ASC");

    let mut stmt = conn.prepare(&sql)?;

    let mut param_names: Vec<&str> = Vec::new();
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref tid) = filter.task_id {
        param_names.push(":task_id");
        param_values.push(Box::new(tid.clone()));
    }
    if let Some(ref action) = filter.action {
        param_names.push(":action");
        param_values.push(Box::new(action.clone()));
    }
    if let Some(ref from) = filter.from {
        param_names.push(":from_date");
        param_values.push(Box::new(from.clone()));
    }
    if let Some(ref to) = filter.to {
        param_names.push(":to_date");
        param_values.push(Box::new(to.clone()));
    }
    if let Some(ref group) = filter.group {
        param_names.push(":group_name");
        param_values.push(Box::new(group.clone()));
    }

    let params: Vec<(&str, &dyn rusqlite::types::ToSql)> = param_names
        .iter()
        .zip(param_values.iter())
        .map(|(&name, val)| (name, val.as_ref() as &dyn rusqlite::types::ToSql))
        .collect();

    let entries = stmt
        .query_map(params.as_slice(), |row| {
            let details_str: Option<String> = row.get(3)?;
            Ok(TaskHistoryEntry {
                id: row.get(0)?,
                task_id: row.get(1)?,
                action: row.get(2)?,
                details: details_str.and_then(|s| serde_json::from_str(&s).ok()),
                created_at: row.get(4)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(entries)
}

pub fn get_stats(conn: &Connection, group: Option<&str>) -> Result<TaskStats> {
    let (sql, params): (String, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(g) = group {
        (
            "SELECT
                COALESCE(SUM(CASE WHEN h.action = 'completed' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN h.action = 'skipped' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN h.action = 'postponed' THEN 1 ELSE 0 END), 0)
             FROM task_history h
             JOIN tasks t ON h.task_id = t.id
             JOIN task_groups g ON t.group_id = g.id
             WHERE g.name = ?1".into(),
            vec![Box::new(g.to_string())],
        )
    } else {
        (
            "SELECT
                COALESCE(SUM(CASE WHEN action = 'completed' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN action = 'skipped' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN action = 'postponed' THEN 1 ELSE 0 END), 0)
             FROM task_history".into(),
            vec![],
        )
    };

    let refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref() as &dyn rusqlite::types::ToSql).collect();

    let (total_completed, total_skipped, total_postponed): (i64, i64, i64) =
        conn.query_row(&sql, refs.as_slice(), |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;

    let avg_postpone: f64 = if let Some(g) = group {
        conn.query_row(
            "SELECT COALESCE(AVG(p.duration_minutes), 0)
             FROM postpone_records p
             JOIN tasks t ON p.task_id = t.id
             JOIN task_groups g ON t.group_id = g.id
             WHERE g.name = ?1",
            [g],
            |row| row.get(0),
        )?
    } else {
        conn.query_row(
            "SELECT COALESCE(AVG(duration_minutes), 0) FROM postpone_records",
            [],
            |row| row.get(0),
        )?
    };

    Ok(TaskStats {
        total_completed,
        total_skipped,
        total_postponed,
        avg_postpone_duration_minutes: avg_postpone,
    })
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
