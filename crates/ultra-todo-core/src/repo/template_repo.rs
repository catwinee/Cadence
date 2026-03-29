use rusqlite::{params, Connection};

use crate::error::{AppError, Result};
use crate::models::template::{Template, TemplateItem};

pub fn insert(
    conn: &Connection,
    id: &str,
    name: &str,
    description: Option<&str>,
    group_id: Option<&str>,
) -> Result<()> {
    let now = chrono::Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO task_templates (id, name, description, group_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, name, description, group_id, &now, &now],
    )?;
    Ok(())
}

pub fn get_by_id(conn: &Connection, id: &str) -> Result<Template> {
    conn.query_row(
        "SELECT t.id, t.name, t.description, t.group_id, t.created_at, t.updated_at,
                g.id, g.name, g.color, g.icon, g.sort_order, g.created_at, g.updated_at
         FROM task_templates t
         LEFT JOIN task_groups g ON t.group_id = g.id
         WHERE t.id = ?1",
        [id],
        |row| {
            let group_id: Option<String> = row.get(6)?;
            let group = group_id.map(|gid| crate::models::group::TaskGroup {
                id: gid,
                name: row.get::<_, String>(7).unwrap_or_default(),
                color: row.get::<_, String>(8).unwrap_or_default(),
                icon: row.get::<_, Option<String>>(9).unwrap_or(None),
                sort_order: row.get::<_, i32>(10).unwrap_or(0),
                created_at: row.get::<_, String>(11).unwrap_or_default(),
                updated_at: row.get::<_, String>(12).unwrap_or_default(),
            });
            Ok(Template {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                group,
                items: None,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        },
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Template '{id}' not found"))
        }
        other => AppError::Database(other),
    })
}

pub fn list(conn: &Connection) -> Result<Vec<Template>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.description, t.group_id, t.created_at, t.updated_at,
                g.id, g.name, g.color, g.icon, g.sort_order, g.created_at, g.updated_at
         FROM task_templates t
         LEFT JOIN task_groups g ON t.group_id = g.id
         ORDER BY t.name",
    )?;
    let templates = stmt
        .query_map([], |row| {
            let group_id: Option<String> = row.get(6)?;
            let group = group_id.map(|gid| crate::models::group::TaskGroup {
                id: gid,
                name: row.get::<_, String>(7).unwrap_or_default(),
                color: row.get::<_, String>(8).unwrap_or_default(),
                icon: row.get::<_, Option<String>>(9).unwrap_or(None),
                sort_order: row.get::<_, i32>(10).unwrap_or(0),
                created_at: row.get::<_, String>(11).unwrap_or_default(),
                updated_at: row.get::<_, String>(12).unwrap_or_default(),
            });
            Ok(Template {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                group,
                items: None,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(templates)
}

pub fn delete(conn: &Connection, id: &str) -> Result<()> {
    let affected = conn.execute("DELETE FROM task_templates WHERE id = ?1", [id])?;
    if affected == 0 {
        return Err(AppError::NotFound(format!("Template '{id}' not found")));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub fn insert_item(
    conn: &Connection,
    id: &str,
    template_id: &str,
    parent_item_id: Option<&str>,
    title: &str,
    description: Option<&str>,
    offset_days: Option<i32>,
    priority: &str,
    tags: Option<&str>,
    notes: Option<&str>,
    custom_fields: Option<&str>,
) -> Result<()> {
    conn.execute(
        "INSERT INTO task_template_items (id, template_id, parent_item_id, title, description,
            relative_due_offset_days, priority, tags, notes, custom_fields, sort_order)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 0)",
        params![id, template_id, parent_item_id, title, description, offset_days, priority, tags, notes, custom_fields],
    )?;
    Ok(())
}

pub fn list_items(conn: &Connection, template_id: &str) -> Result<Vec<TemplateItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, template_id, parent_item_id, title, description,
                relative_due_offset_days, priority, tags, notes, custom_fields, sort_order
         FROM task_template_items
         WHERE template_id = ?1
         ORDER BY sort_order, title",
    )?;
    let items = stmt
        .query_map([template_id], |row| {
            let tags_str: Option<String> = row.get(7)?;
            let cf_str: Option<String> = row.get(9)?;
            Ok(TemplateItem {
                id: row.get(0)?,
                template_id: row.get(1)?,
                parent_item_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                relative_due_offset_days: row.get(5)?,
                priority: row.get(6)?,
                tags: tags_str.and_then(|s| serde_json::from_str(&s).ok()),
                notes: row.get(8)?,
                custom_fields: cf_str.and_then(|s| serde_json::from_str(&s).ok()),
                sort_order: row.get(10)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(items)
}

pub fn get_item_by_id(conn: &Connection, id: &str) -> Result<TemplateItem> {
    conn.query_row(
        "SELECT id, template_id, parent_item_id, title, description,
                relative_due_offset_days, priority, tags, notes, custom_fields, sort_order
         FROM task_template_items WHERE id = ?1",
        [id],
        |row| {
            let tags_str: Option<String> = row.get(7)?;
            let cf_str: Option<String> = row.get(9)?;
            Ok(TemplateItem {
                id: row.get(0)?,
                template_id: row.get(1)?,
                parent_item_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                relative_due_offset_days: row.get(5)?,
                priority: row.get(6)?,
                tags: tags_str.and_then(|s| serde_json::from_str(&s).ok()),
                notes: row.get(8)?,
                custom_fields: cf_str.and_then(|s| serde_json::from_str(&s).ok()),
                sort_order: row.get(10)?,
            })
        },
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => {
            AppError::NotFound(format!("Template item '{id}' not found"))
        }
        other => AppError::Database(other),
    })
}

pub fn find_ids_by_prefix(conn: &Connection, prefix: &str) -> Result<Vec<String>> {
    let pattern = format!("{prefix}%");
    let mut stmt = conn.prepare("SELECT id FROM task_templates WHERE id LIKE ?1")?;
    let ids = stmt
        .query_map([&pattern], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(ids)
}
