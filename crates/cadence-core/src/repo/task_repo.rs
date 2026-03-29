use std::collections::HashMap;

use rusqlite::{params, Connection};

use crate::error::{AppError, Result};
use crate::models::group::TaskGroup;
use crate::models::recurrence::{RecurrencePattern, RecurrenceRule};
use crate::models::task::{Task, TaskFilter};

pub struct TaskRow {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub group_id: Option<String>,
    pub status: String,
    pub priority: String,
    pub tags: Option<String>,
    pub notes: Option<String>,
    pub external_url: Option<String>,
    pub custom_fields: Option<String>,
    pub due_at: Option<String>,
    pub completed_at: Option<String>,
    pub recurrence_rule_id: Option<String>,
    pub postpone_count: i32,
    pub total_postpone_minutes: i64,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
    // Joined group fields
    pub group_name: Option<String>,
    pub group_color: Option<String>,
    pub group_icon: Option<String>,
    pub group_sort_order: Option<i32>,
    pub group_created_at: Option<String>,
    pub group_updated_at: Option<String>,
    // Joined recurrence fields
    pub recurrence_pattern: Option<String>,
    pub recurrence_anchor_mode: Option<String>,
    pub recurrence_anchor_date: Option<String>,
    pub recurrence_created_at: Option<String>,
}

impl TaskRow {
    pub fn into_task(self, now: &str) -> Task {
        let tags: Option<Vec<String>> = self
            .tags
            .as_deref()
            .and_then(|t| serde_json::from_str(t).ok());

        let custom_fields: Option<HashMap<String, serde_json::Value>> = self
            .custom_fields
            .as_deref()
            .and_then(|c| serde_json::from_str(c).ok());

        let is_overdue = self.status == "pending"
            && self
                .due_at
                .as_deref()
                .map(|d| d < now)
                .unwrap_or(false);

        let group = self.group_id.as_ref().map(|gid| TaskGroup {
            id: gid.clone(),
            name: self.group_name.unwrap_or_default(),
            color: self.group_color.unwrap_or_default(),
            icon: self.group_icon,
            sort_order: self.group_sort_order.unwrap_or(0),
            created_at: self.group_created_at.unwrap_or_default(),
            updated_at: self.group_updated_at.unwrap_or_default(),
        });

        let recurrence = self.recurrence_rule_id.as_ref().and_then(|rid| {
            let pattern_str = self.recurrence_pattern.as_deref()?;
            let pattern: RecurrencePattern = serde_json::from_str(pattern_str).ok()?;
            Some(RecurrenceRule {
                id: rid.clone(),
                pattern,
                anchor_mode: self.recurrence_anchor_mode.clone().unwrap_or_default(),
                anchor_date: self.recurrence_anchor_date.clone().unwrap_or_default(),
                created_at: None,
            })
        });

        Task {
            id: self.id,
            title: self.title,
            description: self.description,
            parent_id: self.parent_id,
            group,
            status: self.status,
            priority: self.priority,
            tags,
            notes: self.notes,
            external_url: self.external_url,
            custom_fields,
            due_at: self.due_at,
            completed_at: self.completed_at,
            postpone_count: self.postpone_count,
            total_postpone_minutes: self.total_postpone_minutes,
            recurrence,
            is_overdue,
            history: None,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

const SELECT_TASK_WITH_GROUP: &str = "SELECT
    t.id, t.title, t.description, t.parent_id, t.group_id,
    t.status, t.priority, t.tags, t.notes, t.external_url,
    t.custom_fields, t.due_at, t.completed_at, t.recurrence_rule_id,
    t.postpone_count, t.total_postpone_minutes, t.sort_order,
    t.created_at, t.updated_at,
    g.name, g.color, g.icon, g.sort_order, g.created_at, g.updated_at,
    r.pattern, r.anchor_mode, r.anchor_date, r.created_at
FROM tasks t
LEFT JOIN task_groups g ON t.group_id = g.id
LEFT JOIN recurrence_rules r ON t.recurrence_rule_id = r.id";

fn row_to_task_row(row: &rusqlite::Row) -> rusqlite::Result<TaskRow> {
    Ok(TaskRow {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        parent_id: row.get(3)?,
        group_id: row.get(4)?,
        status: row.get(5)?,
        priority: row.get(6)?,
        tags: row.get(7)?,
        notes: row.get(8)?,
        external_url: row.get(9)?,
        custom_fields: row.get(10)?,
        due_at: row.get(11)?,
        completed_at: row.get(12)?,
        recurrence_rule_id: row.get(13)?,
        postpone_count: row.get(14)?,
        total_postpone_minutes: row.get(15)?,
        sort_order: row.get(16)?,
        created_at: row.get(17)?,
        updated_at: row.get(18)?,
        group_name: row.get(19)?,
        group_color: row.get(20)?,
        group_icon: row.get(21)?,
        group_sort_order: row.get(22)?,
        group_created_at: row.get(23)?,
        group_updated_at: row.get(24)?,
        recurrence_pattern: row.get(25)?,
        recurrence_anchor_mode: row.get(26)?,
        recurrence_anchor_date: row.get(27)?,
        recurrence_created_at: row.get(28)?,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn insert(
    conn: &Connection,
    id: &str,
    title: &str,
    description: Option<&str>,
    parent_id: Option<&str>,
    group_id: Option<&str>,
    priority: &str,
    tags: Option<&str>,
    notes: Option<&str>,
    external_url: Option<&str>,
    custom_fields: Option<&str>,
    due_at: Option<&str>,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO tasks (id, title, description, parent_id, group_id, status, priority,
            tags, notes, external_url, custom_fields, due_at, postpone_count,
            total_postpone_minutes, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'pending', ?6, ?7, ?8, ?9, ?10, ?11, 0, 0, 0, ?12, ?13)",
        params![
            id,
            title,
            description,
            parent_id,
            group_id,
            priority,
            tags,
            notes,
            external_url,
            custom_fields,
            due_at,
            &now,
            &now,
        ],
    )?;
    Ok(())
}

pub fn get_by_id(conn: &Connection, id: &str, now: &str) -> Result<Task> {
    let sql = format!("{SELECT_TASK_WITH_GROUP} WHERE t.id = ?1");
    conn.query_row(&sql, [id], row_to_task_row)
        .map(|r| r.into_task(now))
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("Task '{id}' not found"))
            }
            other => AppError::Database(other),
        })
}

#[allow(clippy::too_many_arguments)]
pub fn update_fields(
    conn: &Connection,
    id: &str,
    title: Option<&str>,
    description: Option<&str>,
    group_id: Option<&str>,
    priority: Option<&str>,
    tags: Option<&str>,
    notes: Option<&str>,
    external_url: Option<&str>,
    custom_fields: Option<&str>,
    due_at: Option<&str>,
    set_group: bool,
    set_due: bool,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    let mut sets = vec!["updated_at = ?1".to_string()];
    let mut param_idx = 2u32;
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(now)];

    macro_rules! maybe_set {
        ($field:expr, $col:expr, $val:expr) => {
            if let Some(v) = $val {
                sets.push(format!("{} = ?{}", $col, param_idx));
                param_values.push(Box::new(v.to_string()));
                param_idx += 1;
                let _ = $field;
            }
        };
    }

    maybe_set!(title, "title", title);
    maybe_set!(description, "description", description);
    maybe_set!(priority, "priority", priority);
    maybe_set!(tags, "tags", tags);
    maybe_set!(notes, "notes", notes);
    maybe_set!(external_url, "external_url", external_url);
    maybe_set!(custom_fields, "custom_fields", custom_fields);

    if set_group {
        sets.push(format!("group_id = ?{param_idx}"));
        param_values.push(match group_id {
            Some(g) => Box::new(g.to_string()),
            None => Box::new(None::<String>),
        });
        param_idx += 1;
    }

    if set_due {
        sets.push(format!("due_at = ?{param_idx}"));
        param_values.push(match due_at {
            Some(d) => Box::new(d.to_string()),
            None => Box::new(None::<String>),
        });
        param_idx += 1;
    }

    let _ = param_idx;

    // Always need the id at the end
    let sql = format!(
        "UPDATE tasks SET {} WHERE id = ?{}",
        sets.join(", "),
        param_values.len() + 1
    );
    param_values.push(Box::new(id.to_string()));

    let params_refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|b| b.as_ref()).collect();
    let changed = conn.execute(&sql, params_refs.as_slice())?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Task '{id}' not found")));
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: &str) -> Result<(String, String)> {
    let (title, _status): (String, String) = conn
        .query_row(
            "SELECT title, status FROM tasks WHERE id = ?1",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => {
                AppError::NotFound(format!("Task '{id}' not found"))
            }
            other => AppError::Database(other),
        })?;
    conn.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
    Ok((id.to_string(), title))
}

pub fn list(conn: &Connection, filter: &TaskFilter, now: &str) -> Result<Vec<Task>> {
    let mut conditions = Vec::new();
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    let mut param_idx = 1u32;

    if !filter.include_all {
        if let Some(ref status) = filter.status {
            conditions.push(format!("t.status = ?{param_idx}"));
            param_values.push(Box::new(status.clone()));
            param_idx += 1;
        } else {
            conditions.push("t.status = 'pending'".to_string());
        }
    } else if let Some(ref status) = filter.status {
        conditions.push(format!("t.status = ?{param_idx}"));
        param_values.push(Box::new(status.clone()));
        param_idx += 1;
    }

    if let Some(ref group) = filter.group {
        conditions.push(format!("g.name = ?{param_idx}"));
        param_values.push(Box::new(group.clone()));
        param_idx += 1;
    }

    if let Some(ref tag) = filter.tag {
        conditions.push(format!(
            "EXISTS (SELECT 1 FROM json_each(t.tags) WHERE json_each.value = ?{param_idx})"
        ));
        param_values.push(Box::new(tag.clone()));
        param_idx += 1;
    }

    if let Some(ref priority) = filter.priority {
        conditions.push(format!("t.priority = ?{param_idx}"));
        param_values.push(Box::new(priority.clone()));
        param_idx += 1;
    }

    if let Some(ref due_before) = filter.due_before {
        conditions.push(format!("t.due_at <= ?{param_idx}"));
        param_values.push(Box::new(due_before.clone()));
        param_idx += 1;
    }

    if let Some(ref due_after) = filter.due_after {
        conditions.push(format!("t.due_at >= ?{param_idx}"));
        param_values.push(Box::new(due_after.clone()));
        param_idx += 1;
    }

    if filter.overdue_only {
        conditions.push(format!(
            "(t.status = 'pending' AND t.due_at IS NOT NULL AND t.due_at < ?{param_idx})"
        ));
        param_values.push(Box::new(now.to_string()));
        param_idx += 1;
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };

    // Bind `now` for the overdue sort expression
    let overdue_sort_param_idx = param_idx;
    param_values.push(Box::new(now.to_string()));
    let _ = param_idx;

    let order_clause = build_order_clause(filter.sort_by.as_deref(), overdue_sort_param_idx);

    let sql = format!("{SELECT_TASK_WITH_GROUP}{where_clause} ORDER BY {order_clause}");

    let params_refs: Vec<&dyn rusqlite::types::ToSql> =
        param_values.iter().map(|b| b.as_ref()).collect();
    let mut stmt = conn.prepare(&sql)?;
    let tasks = stmt
        .query_map(params_refs.as_slice(), row_to_task_row)?
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .map(|r| r.into_task(now))
        .collect();

    Ok(tasks)
}

pub fn update_status(
    conn: &Connection,
    id: &str,
    new_status: &str,
    completed_at: Option<&str>,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    let changed = conn.execute(
        "UPDATE tasks SET status = ?1, completed_at = ?2, updated_at = ?3 WHERE id = ?4",
        params![new_status, completed_at, &now, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Task '{id}' not found")));
    }
    Ok(())
}

pub fn update_due_and_postpone(
    conn: &Connection,
    id: &str,
    new_due: &str,
    postpone_count: i32,
    total_postpone_minutes: i64,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    let changed = conn.execute(
        "UPDATE tasks SET due_at = ?1, postpone_count = ?2, total_postpone_minutes = ?3, updated_at = ?4 WHERE id = ?5",
        params![new_due, postpone_count, total_postpone_minutes, &now, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Task '{id}' not found")));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn insert_postpone_record(
    conn: &Connection,
    id: &str,
    task_id: &str,
    postponed_at: &str,
    original_due: &str,
    new_due: &str,
    reason: Option<&str>,
    duration_minutes: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO postpone_records (id, task_id, postponed_at, original_due, new_due, reason, duration_minutes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, task_id, postponed_at, original_due, new_due, reason, duration_minutes],
    )?;
    Ok(())
}

pub fn delete_latest_postpone_record(conn: &Connection, task_id: &str) -> Result<()> {
    conn.execute(
        "DELETE FROM postpone_records WHERE id = (
            SELECT id FROM postpone_records
            WHERE task_id = ?1
            ORDER BY postponed_at DESC LIMIT 1
        )",
        [task_id],
    )?;
    Ok(())
}

pub fn find_ids_by_prefix(conn: &Connection, prefix: &str) -> Result<Vec<String>> {
    let pattern = format!("{prefix}%");
    let mut stmt = conn.prepare("SELECT id FROM tasks WHERE id LIKE ?1")?;
    let ids = stmt
        .query_map([&pattern], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(ids)
}

pub fn get_children(conn: &Connection, parent_id: &str, now: &str) -> Result<Vec<Task>> {
    let sql = format!(
        "{SELECT_TASK_WITH_GROUP} WHERE t.parent_id = ?1 ORDER BY t.sort_order, t.created_at"
    );
    let mut stmt = conn.prepare(&sql)?;
    let tasks = stmt
        .query_map([parent_id], row_to_task_row)?
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .map(|r| r.into_task(now))
        .collect();
    Ok(tasks)
}

pub fn set_recurrence_rule_id(conn: &Connection, task_id: &str, rule_id: &str) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE tasks SET recurrence_rule_id = ?1, updated_at = ?2 WHERE id = ?3",
        params![rule_id, &now, task_id],
    )?;
    Ok(())
}

pub fn has_children(conn: &Connection, id: &str) -> Result<bool> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM tasks WHERE parent_id = ?1", [id], |row| {
            row.get(0)
        })?;
    Ok(count > 0)
}

fn build_order_clause(sort_by: Option<&str>, now_param_idx: u32) -> String {
    let overdue_prefix = format!(
        "CASE WHEN t.status = 'pending' AND t.due_at IS NOT NULL AND t.due_at < ?{now_param_idx} THEN 0 ELSE 1 END"
    );

    let secondary = match sort_by {
        Some("priority") => {
            "CASE t.priority
                WHEN 'urgent' THEN 0
                WHEN 'high'   THEN 1
                WHEN 'medium' THEN 2
                WHEN 'low'    THEN 3
                ELSE 4
             END"
        }
        Some("created") => "t.created_at",
        Some("group") => "g.name",
        _ => "t.due_at IS NULL, t.due_at",
    };

    format!("{overdue_prefix}, {secondary}")

}
