use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskGroup {
    pub id: String,
    pub name: String,
    pub color: String,
    pub icon: Option<String>,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug)]
pub struct CreateGroupInput {
    pub name: String,
    pub color: String,
    pub icon: Option<String>,
}

#[derive(Debug, Default)]
pub struct UpdateGroupInput {
    pub name: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}
