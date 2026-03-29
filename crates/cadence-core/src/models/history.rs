use serde::{Deserialize, Serialize};

use super::task::Task;

#[derive(Debug, Clone, Serialize)]
pub struct PostponeRecord {
    pub id: String,
    pub task_id: String,
    pub postponed_at: String,
    pub original_due: String,
    pub new_due: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub duration_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskHistoryEntry {
    pub id: String,
    pub task_id: String,
    pub action: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct UndoResult {
    pub action: String,
    pub task: Task,
}

#[derive(Debug, Default)]
pub struct HistoryFilter {
    pub task_id: Option<String>,
    pub group: Option<String>,
    pub action: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TaskStats {
    pub total_completed: i64,
    pub total_skipped: i64,
    pub total_postponed: i64,
    pub avg_postpone_duration_minutes: f64,
}
