use serde::Serialize;

use super::group::TaskGroup;

#[derive(Debug, Clone, Serialize)]
pub struct Template {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<TaskGroup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<TemplateItem>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateItem {
    pub id: String,
    pub template_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_item_id: Option<String>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_due_offset_days: Option<i32>,
    pub priority: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<std::collections::HashMap<String, serde_json::Value>>,
    pub sort_order: i32,
}

pub struct CreateTemplateInput {
    pub name: String,
    pub description: Option<String>,
    pub group_name: Option<String>,
}

pub struct AddTemplateItemInput {
    pub template_id: String,
    pub parent_item_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub relative_due_offset_days: Option<i32>,
    pub priority: Option<String>,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
    pub custom_fields: Option<std::collections::HashMap<String, serde_json::Value>>,
}
