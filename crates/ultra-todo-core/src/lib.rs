pub mod db;
pub mod error;
pub mod migrations;
pub mod models;
pub mod repo;

use std::collections::HashMap;
use std::path::Path;

use rusqlite::Connection;

use error::{AppError, Result};
use models::*;

pub struct App {
    conn: Connection,
}

impl App {
    pub fn new(db_path: &Path) -> Result<Self> {
        let conn = db::open(db_path)?;
        Ok(Self { conn })
    }

    pub fn new_in_memory() -> Result<Self> {
        let conn = db::open_in_memory()?;
        Ok(Self { conn })
    }

    fn now_str(&self) -> String {
        chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }

    // ── Task CRUD ────────────────────────────────────────────────────

    pub fn create_task(&self, input: CreateTaskInput) -> Result<Task> {
        if input.title.trim().is_empty() {
            return Err(AppError::Validation("Title cannot be empty".into()));
        }

        let id = uuid::Uuid::new_v4().to_string();

        let priority = input.priority.as_deref().unwrap_or("none");
        validate_priority(priority)?;

        let group_id = match &input.group_name {
            Some(name) => {
                let g = repo::group_repo::get_by_name(&self.conn, name)?;
                Some(g.id)
            }
            None => {
                let g = repo::group_repo::get_by_name(&self.conn, "Ungrouped")?;
                Some(g.id)
            }
        };

        let tags_json = input
            .tags
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        let custom_json = input
            .custom_fields
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        let due_at = input
            .due_at
            .as_deref()
            .map(normalize_date)
            .transpose()?;

        repo::task_repo::insert(
            &self.conn,
            &id,
            &input.title,
            input.description.as_deref(),
            input.parent_id.as_deref(),
            group_id.as_deref(),
            priority,
            tags_json.as_deref(),
            input.notes.as_deref(),
            input.external_url.as_deref(),
            custom_json.as_deref(),
            due_at.as_deref(),
        )?;

        let now = self.now_str();
        repo::task_repo::get_by_id(&self.conn, &id, &now)
    }

    pub fn get_task(&self, id: &str) -> Result<Task> {
        let now = self.now_str();
        repo::task_repo::get_by_id(&self.conn, id, &now)
    }

    pub fn update_task(&self, id: &str, input: UpdateTaskInput) -> Result<Task> {
        if let Some(ref title) = input.title {
            if title.trim().is_empty() {
                return Err(AppError::Validation("Title cannot be empty".into()));
            }
        }
        if let Some(ref p) = input.priority {
            validate_priority(p)?;
        }

        let group_id = match &input.group_name {
            Some(name) => {
                let g = repo::group_repo::get_by_name(&self.conn, name)?;
                Some(g.id)
            }
            None => None,
        };

        let tags_json = input
            .tags
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        // For custom fields: merge with existing
        let merged_custom = if let Some(ref new_cf) = input.custom_fields {
            let now = self.now_str();
            let existing = repo::task_repo::get_by_id(&self.conn, id, &now)?;
            let mut merged: HashMap<String, serde_json::Value> =
                existing.custom_fields.unwrap_or_default();
            for (k, v) in new_cf {
                merged.insert(k.clone(), serde_json::Value::String(v.clone()));
            }
            Some(serde_json::to_string(&merged)?)
        } else {
            None
        };

        let due_at = input
            .due_at
            .as_deref()
            .map(normalize_date)
            .transpose()?;

        repo::task_repo::update_fields(
            &self.conn,
            id,
            input.title.as_deref(),
            input.description.as_deref(),
            group_id.as_deref(),
            input.priority.as_deref(),
            tags_json.as_deref(),
            input.notes.as_deref(),
            input.external_url.as_deref(),
            merged_custom.as_deref(),
            due_at.as_deref(),
            input.group_name.is_some(),
            input.due_at.is_some(),
        )?;

        let now = self.now_str();
        repo::task_repo::get_by_id(&self.conn, id, &now)
    }

    pub fn delete_task(&self, id: &str) -> Result<DeleteResult> {
        let (del_id, title) = repo::task_repo::delete(&self.conn, id)?;
        Ok(DeleteResult {
            id: del_id,
            title,
            deleted: true,
        })
    }

    pub fn list_tasks(&self, filter: TaskFilter) -> Result<Vec<Task>> {
        let now = self.now_str();
        repo::task_repo::list(&self.conn, &filter, &now)
    }

    // ── Group Operations ─────────────────────────────────────────────

    pub fn create_group(&self, input: CreateGroupInput) -> Result<TaskGroup> {
        let id = uuid::Uuid::new_v4().to_string();
        repo::group_repo::insert(&self.conn, &id, &input)
    }

    pub fn update_group(&self, id: &str, input: UpdateGroupInput) -> Result<TaskGroup> {
        repo::group_repo::update(&self.conn, id, &input)
    }

    pub fn delete_group(&self, id: &str) -> Result<()> {
        repo::group_repo::delete(&self.conn, id)
    }

    pub fn list_groups(&self) -> Result<Vec<TaskGroup>> {
        repo::group_repo::list(&self.conn)
    }

    // ── Settings ─────────────────────────────────────────────────────

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        repo::settings_repo::get(&self.conn, key)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        repo::settings_repo::set(&self.conn, key, value)
    }

    pub fn list_settings(&self) -> Result<HashMap<String, String>> {
        repo::settings_repo::list(&self.conn)
    }
}

fn validate_priority(p: &str) -> Result<()> {
    match p {
        "none" | "low" | "medium" | "high" | "urgent" => Ok(()),
        _ => Err(AppError::Validation(format!(
            "Invalid priority '{p}'. Must be one of: none, low, medium, high, urgent"
        ))),
    }
}

/// Normalize a user-provided date string to ISO 8601 UTC.
/// Accepts YYYY-MM-DD (treated as T00:00:00Z) or full ISO 8601.
fn normalize_date(input: &str) -> Result<String> {
    if let Ok(dt) = chrono::NaiveDate::parse_from_str(input, "%Y-%m-%d") {
        return Ok(format!("{}T00:00:00Z", dt));
    }
    if chrono::DateTime::parse_from_rfc3339(input).is_ok() {
        return Ok(input.to_string());
    }
    // Try parsing without timezone (assume UTC)
    if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(input, "%Y-%m-%dT%H:%M:%S") {
        return Ok(format!("{}Z", dt));
    }
    Err(AppError::Validation(format!(
        "Invalid date '{input}'. Use YYYY-MM-DD or ISO 8601 format"
    )))
}

#[cfg(test)]
mod tests;
