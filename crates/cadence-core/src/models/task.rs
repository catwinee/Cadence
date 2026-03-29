use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::group::TaskGroup;
use super::history::TaskHistoryEntry;
use super::recurrence::RecurrenceRule;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<TaskGroup>,
    pub status: String,
    pub priority: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<HashMap<String, serde_json::Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    pub postpone_count: i32,
    pub total_postpone_minutes: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<RecurrenceRule>,
    pub is_overdue: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<Vec<TaskHistoryEntry>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Default)]
pub struct CreateTaskInput {
    pub title: String,
    pub description: Option<String>,
    pub parent_id: Option<String>,
    pub group_name: Option<String>,
    pub priority: Option<String>,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
    pub external_url: Option<String>,
    pub custom_fields: Option<HashMap<String, String>>,
    pub due_at: Option<String>,
    pub recurrence_pattern: Option<String>,
    pub anchor_mode: Option<String>,
    pub lunar_leap: bool,
}

#[derive(Debug, Default)]
pub struct UpdateTaskInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub group_name: Option<String>,
    pub priority: Option<String>,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
    pub external_url: Option<String>,
    pub custom_fields: Option<HashMap<String, String>>,
    pub due_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskTree {
    #[serde(flatten)]
    pub task: Task,
    pub children: Vec<TaskTree>,
}

#[derive(Debug, Default)]
pub struct TaskFilter {
    pub status: Option<String>,
    pub group: Option<String>,
    pub tag: Option<String>,
    pub priority: Option<String>,
    pub due_before: Option<String>,
    pub due_after: Option<String>,
    pub overdue_only: bool,
    pub include_all: bool,
    pub sort_by: Option<String>,
    pub tree: bool,
}

#[derive(Debug, Serialize)]
pub struct DeleteResult {
    pub id: String,
    pub title: String,
    pub deleted: bool,
}
