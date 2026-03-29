pub mod db;
pub mod error;
pub mod migrations;
pub mod models;
pub mod repo;

use std::collections::HashMap;
use std::path::Path;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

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

    fn overdue_now_str(&self) -> String {
        let day_start: i64 = repo::settings_repo::get(&self.conn, "day_start_hour")
            .ok()
            .flatten()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let adjusted = chrono::Utc::now() - chrono::Duration::hours(day_start);
        adjusted.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    }

    // ── ID Prefix Resolution ─────────────────────────────────────────

    pub fn resolve_task_id(&self, prefix: &str) -> Result<String> {
        let mut ids = repo::task_repo::find_ids_by_prefix(&self.conn, prefix)?;
        match ids.len() {
            0 => Err(AppError::NotFound(format!("No task matching prefix '{prefix}'"))),
            1 => Ok(ids.swap_remove(0)),
            n => Err(AppError::AmbiguousId(format!(
                "Prefix '{prefix}' matches {n} tasks"
            ))),
        }
    }

    pub fn resolve_group_id(&self, prefix: &str) -> Result<String> {
        let mut ids = repo::group_repo::find_ids_by_prefix(&self.conn, prefix)?;
        match ids.len() {
            0 => Err(AppError::NotFound(format!("No group matching prefix '{prefix}'"))),
            1 => Ok(ids.swap_remove(0)),
            n => Err(AppError::AmbiguousId(format!(
                "Prefix '{prefix}' matches {n} groups"
            ))),
        }
    }

    // ── Task CRUD ────────────────────────────────────────────────────

    pub fn create_task(&self, input: CreateTaskInput) -> Result<Task> {
        if input.title.trim().is_empty() {
            return Err(AppError::Validation("Title cannot be empty".into()));
        }

        let id = uuid::Uuid::new_v4().to_string();

        let priority = input.priority.as_deref().unwrap_or("none");
        validate_priority(priority)?;

        let group_id = match (&input.group_name, &input.parent_id) {
            (Some(name), _) => {
                let g = repo::group_repo::get_by_name(&self.conn, name)?;
                Some(g.id)
            }
            (None, Some(parent_id)) => {
                let now = self.now_str();
                let parent = repo::task_repo::get_by_id(&self.conn, parent_id, &now)?;
                parent.group.map(|g| g.id)
            }
            (None, None) => {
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

        let history_id = uuid::Uuid::new_v4().to_string();
        let now_for_history = self.now_str();
        repo::history_repo::insert(&self.conn, &history_id, &id, "created", None, &now_for_history)?;

        if let Some(ref pattern_str) = input.recurrence_pattern {
            let mut pattern = models::recurrence::parse_recurrence_pattern(pattern_str)
                .map_err(AppError::Validation)?;

            if let models::RecurrencePattern::YearlyLunar { ref mut leap_month, .. } = pattern {
                *leap_month = input.lunar_leap;
            }

            let anchor_mode = match &pattern {
                models::RecurrencePattern::Simple { .. } => {
                    input.anchor_mode.as_deref().unwrap_or("fixed").to_string()
                }
                _ => "fixed".to_string(),
            };

            if anchor_mode != "fixed" && anchor_mode != "floating" {
                return Err(AppError::Validation(format!(
                    "Invalid anchor mode '{}'. Must be 'fixed' or 'floating'",
                    anchor_mode
                )));
            }

            let anchor_date = due_at.as_deref().ok_or_else(|| {
                AppError::Validation("Recurring tasks require a --due date".into())
            })?;

            let rule_id = uuid::Uuid::new_v4().to_string();
            let now = self.now_str();
            let pattern_json = serde_json::to_string(&pattern)?;
            repo::recurrence_repo::insert(
                &self.conn,
                &rule_id,
                &pattern_json,
                &anchor_mode,
                anchor_date,
                &now,
            )?;
            repo::task_repo::set_recurrence_rule_id(&self.conn, &id, &rule_id)?;
        }

        let now = self.now_str();
        repo::task_repo::get_by_id(&self.conn, &id, &now)
    }

    pub fn get_task(&self, id: &str) -> Result<Task> {
        let now = self.overdue_now_str();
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

    pub fn delete_task(&self, id: &str, force: bool) -> Result<DeleteResult> {
        if !force && repo::task_repo::has_children(&self.conn, id)? {
            return Err(AppError::DeleteRequiresConfirm(
                "Task has subtasks. Use --yes to confirm cascading delete.".into(),
            ));
        }
        let (del_id, title) = repo::task_repo::delete(&self.conn, id)?;
        Ok(DeleteResult {
            id: del_id,
            title,
            deleted: true,
        })
    }

    pub fn list_tasks(&self, filter: TaskFilter) -> Result<Vec<Task>> {
        let now = self.overdue_now_str();
        let tasks = repo::task_repo::list(&self.conn, &filter, &now)?;
        if filter.tree {
            return Ok(self.build_root_only(&tasks));
        }
        Ok(tasks)
    }

    pub fn get_task_tree(&self, id: &str) -> Result<TaskTree> {
        let task = self.get_task(id)?;
        let children = self.build_children_recursive(id)?;
        Ok(TaskTree { task, children })
    }

    fn build_children_recursive(&self, parent_id: &str) -> Result<Vec<TaskTree>> {
        let now = self.overdue_now_str();
        let children = repo::task_repo::get_children(&self.conn, parent_id, &now)?;
        let mut trees = Vec::new();
        for child in children {
            let grandchildren = self.build_children_recursive(&child.id)?;
            trees.push(TaskTree {
                task: child,
                children: grandchildren,
            });
        }
        Ok(trees)
    }

    fn build_root_only(&self, tasks: &[Task]) -> Vec<Task> {
        tasks.iter().filter(|t| t.parent_id.is_none()).cloned().collect()
    }

    pub fn list_tasks_tree(&self, filter: TaskFilter) -> Result<Vec<TaskTree>> {
        let now = self.overdue_now_str();
        let tasks = repo::task_repo::list(&self.conn, &filter, &now)?;
        let roots: Vec<&Task> = tasks.iter().filter(|t| t.parent_id.is_none()).collect();
        let mut trees = Vec::new();
        for root in roots {
            let children = self.build_children_recursive(&root.id)?;
            trees.push(TaskTree {
                task: root.clone(),
                children,
            });
        }
        Ok(trees)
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

    // ── State Transitions ──────────────────────────────────────────────

    pub fn complete_task(&self, id: &str) -> Result<Task> {
        let task = self.get_task(id)?;
        ensure_pending(&task)?;

        let now = self.now_str();
        repo::task_repo::update_status(&self.conn, id, "completed", Some(&now))?;

        let history_id = uuid::Uuid::new_v4().to_string();
        let details = serde_json::json!({ "completed_at": &now });
        repo::history_repo::insert(
            &self.conn,
            &history_id,
            id,
            "completed",
            Some(&details.to_string()),
            &now,
        )?;

        self.save_undo_state(&UndoState {
            action: "complete".into(),
            task_id: id.into(),
            previous_status: task.status.clone(),
            previous_completed_at: task.completed_at.clone(),
            previous_due_at: None,
            previous_postpone_count: None,
            previous_total_postpone_minutes: None,
        })?;

        if task.recurrence.is_some() {
            self.generate_next_recurrence_instance(&task, &now)?;
        }

        self.get_task(id)
    }

    pub fn skip_task(&self, id: &str) -> Result<Task> {
        let task = self.get_task(id)?;
        ensure_pending(&task)?;

        let now = self.now_str();
        repo::task_repo::update_status(&self.conn, id, "skipped", Some(&now))?;

        let history_id = uuid::Uuid::new_v4().to_string();
        let details = serde_json::json!({ "skipped_at": &now });
        repo::history_repo::insert(
            &self.conn,
            &history_id,
            id,
            "skipped",
            Some(&details.to_string()),
            &now,
        )?;

        self.save_undo_state(&UndoState {
            action: "skip".into(),
            task_id: id.into(),
            previous_status: task.status.clone(),
            previous_completed_at: task.completed_at.clone(),
            previous_due_at: None,
            previous_postpone_count: None,
            previous_total_postpone_minutes: None,
        })?;

        if task.recurrence.is_some() {
            self.generate_next_recurrence_instance(&task, &now)?;
        }

        self.get_task(id)
    }

    pub fn cancel_task(&self, id: &str) -> Result<Task> {
        let task = self.get_task(id)?;
        ensure_pending(&task)?;

        let now = self.now_str();
        repo::task_repo::update_status(&self.conn, id, "cancelled", None)?;

        let history_id = uuid::Uuid::new_v4().to_string();
        repo::history_repo::insert(&self.conn, &history_id, id, "cancelled", None, &now)?;

        self.save_undo_state(&UndoState {
            action: "cancel".into(),
            task_id: id.into(),
            previous_status: task.status.clone(),
            previous_completed_at: task.completed_at.clone(),
            previous_due_at: None,
            previous_postpone_count: None,
            previous_total_postpone_minutes: None,
        })?;

        self.get_task(id)
    }

    pub fn postpone_task(
        &self,
        id: &str,
        new_due: &str,
        reason: Option<&str>,
    ) -> Result<Task> {
        let task = self.get_task(id)?;
        ensure_pending(&task)?;

        let original_due = task.due_at.as_deref().ok_or_else(|| {
            AppError::Validation("Cannot postpone a task without a due date".into())
        })?;

        let new_due_normalized = normalize_date(new_due)?;
        let duration_minutes = compute_duration_minutes(original_due, &new_due_normalized);

        let now = self.now_str();
        let record_id = uuid::Uuid::new_v4().to_string();

        repo::task_repo::insert_postpone_record(
            &self.conn,
            &record_id,
            id,
            &now,
            original_due,
            &new_due_normalized,
            reason,
            duration_minutes,
        )?;

        let new_count = task.postpone_count + 1;
        let new_total = task.total_postpone_minutes + duration_minutes;
        repo::task_repo::update_due_and_postpone(
            &self.conn,
            id,
            &new_due_normalized,
            new_count,
            new_total,
        )?;

        let history_id = uuid::Uuid::new_v4().to_string();
        let details = serde_json::json!({
            "from": original_due,
            "to": &new_due_normalized,
            "reason": reason,
        });
        repo::history_repo::insert(
            &self.conn,
            &history_id,
            id,
            "postponed",
            Some(&details.to_string()),
            &now,
        )?;

        self.save_undo_state(&UndoState {
            action: "postpone".into(),
            task_id: id.into(),
            previous_status: task.status.clone(),
            previous_completed_at: None,
            previous_due_at: task.due_at.clone(),
            previous_postpone_count: Some(task.postpone_count),
            previous_total_postpone_minutes: Some(task.total_postpone_minutes),
        })?;

        self.get_task(id)
    }

    pub fn undo(&self) -> Result<UndoResult> {
        let undo_json = repo::settings_repo::get(&self.conn, "_undo_state")?
            .ok_or(AppError::NothingToUndo)?;

        let state: UndoState = serde_json::from_str(&undo_json)
            .map_err(|_| AppError::Internal("Corrupt undo state".into()))?;

        match state.action.as_str() {
            "complete" => {
                repo::task_repo::update_status(
                    &self.conn,
                    &state.task_id,
                    &state.previous_status,
                    state.previous_completed_at.as_deref(),
                )?;
                repo::history_repo::delete_latest_by_task_and_action(
                    &self.conn,
                    &state.task_id,
                    "completed",
                )?;
            }
            "skip" => {
                repo::task_repo::update_status(
                    &self.conn,
                    &state.task_id,
                    &state.previous_status,
                    state.previous_completed_at.as_deref(),
                )?;
                repo::history_repo::delete_latest_by_task_and_action(
                    &self.conn,
                    &state.task_id,
                    "skipped",
                )?;
            }
            "cancel" => {
                repo::task_repo::update_status(
                    &self.conn,
                    &state.task_id,
                    &state.previous_status,
                    state.previous_completed_at.as_deref(),
                )?;
                repo::history_repo::delete_latest_by_task_and_action(
                    &self.conn,
                    &state.task_id,
                    "cancelled",
                )?;
            }
            "postpone" => {
                let prev_due = state.previous_due_at.as_deref().unwrap_or("");
                let prev_count = state.previous_postpone_count.unwrap_or(0);
                let prev_total = state.previous_total_postpone_minutes.unwrap_or(0);

                repo::task_repo::update_due_and_postpone(
                    &self.conn,
                    &state.task_id,
                    prev_due,
                    prev_count,
                    prev_total,
                )?;
                repo::task_repo::delete_latest_postpone_record(&self.conn, &state.task_id)?;
                repo::history_repo::delete_latest_by_task_and_action(
                    &self.conn,
                    &state.task_id,
                    "postponed",
                )?;
            }
            _ => {
                return Err(AppError::Internal(format!(
                    "Unknown undo action: {}",
                    state.action
                )));
            }
        }

        repo::settings_repo::delete(&self.conn, "_undo_state")?;

        let action_name = format!("undo_{}", state.action);
        let task = self.get_task(&state.task_id)?;
        Ok(UndoResult {
            action: action_name,
            task,
        })
    }

    // ── Recurrence ──────────────────────────────────────────────────────

    fn generate_next_recurrence_instance(&self, task: &Task, completion_time: &str) -> Result<()> {
        let rule = task.recurrence.as_ref().ok_or_else(|| {
            AppError::Internal("generate_next_recurrence_instance called on non-recurring task".into())
        })?;
        let current_due = task.due_at.as_deref().unwrap_or(&rule.anchor_date);

        let next_due = match &rule.pattern {
            models::RecurrencePattern::Simple { value, unit } => {
                if rule.anchor_mode == "floating" {
                    calculate_next_simple_due(completion_time, *value, unit)
                } else {
                    calculate_next_fixed_due(&rule.anchor_date, current_due, *value, unit)
                }
            }
            models::RecurrencePattern::WeeklyOnDays { days } => {
                calculate_next_weekly_on_days(current_due, days)
            }
            models::RecurrencePattern::MonthlyOnDay { day } => {
                calculate_next_monthly_on_day(current_due, *day)
            }
            models::RecurrencePattern::MonthlyOnNthWeekday { nth, weekday } => {
                calculate_next_monthly_nth_weekday(current_due, nth, weekday)
            }
            models::RecurrencePattern::YearlyLunar { month, day, leap_month } => {
                calculate_next_yearly_lunar(current_due, *month, *day, *leap_month)
            }
        };

        let next_due = match next_due {
            Some(d) => d,
            None => return Ok(()),
        };

        let new_id = uuid::Uuid::new_v4().to_string();
        let now = self.now_str();

        let group_id_str: Option<String> = task.group.as_ref().map(|g| g.id.clone());
        repo::task_repo::insert(
            &self.conn,
            &new_id,
            &task.title,
            task.description.as_deref(),
            task.parent_id.as_deref(),
            group_id_str.as_deref(),
            &task.priority,
            task.tags.as_ref().and_then(|t| serde_json::to_string(t).ok()).as_deref(),
            task.notes.as_deref(),
            task.external_url.as_deref(),
            task.custom_fields.as_ref().and_then(|c| serde_json::to_string(c).ok()).as_deref(),
            Some(&next_due),
        )?;
        repo::task_repo::set_recurrence_rule_id(&self.conn, &new_id, &rule.id)?;

        let history_id = uuid::Uuid::new_v4().to_string();
        let details = serde_json::json!({ "generated_from": task.id, "due_at": &next_due });
        repo::history_repo::insert(
            &self.conn,
            &history_id,
            &new_id,
            "created",
            Some(&details.to_string()),
            &now,
        )?;

        Ok(())
    }

    pub fn project_recurrences(&self, from: &str, to: &str) -> Result<Vec<ProjectedTask>> {
        let from_norm = normalize_date(from)?;
        let to_norm = normalize_date(to)?;

        let recurring = repo::recurrence_repo::list_recurring_tasks(&self.conn)?;
        let mut projections = Vec::new();

        for info in &recurring {
            let pattern: models::RecurrencePattern = match serde_json::from_str(&info.pattern_json) {
                Ok(p) => p,
                Err(_) => continue,
            };

            let current_due = info.task_due_at.as_deref().unwrap_or(&info.anchor_date);
            let mut due = current_due.to_string();

            for _ in 0..365 {
                let next = match &pattern {
                    models::RecurrencePattern::Simple { value, unit } => {
                        calculate_next_fixed_due(&info.anchor_date, &due, *value, unit)
                    }
                    models::RecurrencePattern::WeeklyOnDays { days } => {
                        calculate_next_weekly_on_days(&due, days)
                    }
                    models::RecurrencePattern::MonthlyOnDay { day } => {
                        calculate_next_monthly_on_day(&due, *day)
                    }
                    models::RecurrencePattern::MonthlyOnNthWeekday { nth, weekday } => {
                        calculate_next_monthly_nth_weekday(&due, nth, weekday)
                    }
                    models::RecurrencePattern::YearlyLunar { month, day, leap_month } => {
                        calculate_next_yearly_lunar(&due, *month, *day, *leap_month)
                    }
                };
                match next {
                    Some(d) if d <= to_norm => {
                        if d >= from_norm {
                            projections.push(ProjectedTask {
                                title: info.task_title.clone(),
                                due_at: d.clone(),
                                recurrence_rule_id: info.rule_id.clone(),
                                virtual_instance: true,
                            });
                        }
                        due = d;
                    }
                    _ => break,
                }
            }
        }

        projections.sort_by(|a, b| a.due_at.cmp(&b.due_at));
        Ok(projections)
    }

    // ── History & Statistics ─────────────────────────────────────────────

    pub fn get_task_history(&self, task_id: &str) -> Result<Vec<TaskHistoryEntry>> {
        self.get_task(task_id)?;
        repo::history_repo::list_by_task(&self.conn, task_id)
    }

    pub fn list_history(&self, filter: HistoryFilter) -> Result<Vec<TaskHistoryEntry>> {
        repo::history_repo::list_filtered(&self.conn, &filter)
    }

    pub fn get_stats(&self, group: Option<&str>) -> Result<TaskStats> {
        repo::history_repo::get_stats(&self.conn, group)
    }

    pub fn get_task_with_history(&self, id: &str) -> Result<Task> {
        let mut task = self.get_task(id)?;
        let history = repo::history_repo::list_by_task(&self.conn, id)?;
        task.history = Some(history);
        Ok(task)
    }

    // ── Templates ─────────────────────────────────────────────────────

    pub fn create_template(&self, input: CreateTemplateInput) -> Result<Template> {
        if input.name.trim().is_empty() {
            return Err(AppError::Validation("Template name cannot be empty".into()));
        }

        let id = uuid::Uuid::new_v4().to_string();
        let group_id = input
            .group_name
            .as_deref()
            .map(|name| repo::group_repo::get_by_name(&self.conn, name).map(|g| g.id))
            .transpose()?;

        repo::template_repo::insert(
            &self.conn,
            &id,
            &input.name,
            input.description.as_deref(),
            group_id.as_deref(),
        )?;

        repo::template_repo::get_by_id(&self.conn, &id)
    }

    pub fn get_template(&self, id: &str) -> Result<Template> {
        let mut tpl = repo::template_repo::get_by_id(&self.conn, id)?;
        let items = repo::template_repo::list_items(&self.conn, id)?;
        tpl.items = Some(items);
        Ok(tpl)
    }

    pub fn list_templates(&self) -> Result<Vec<Template>> {
        repo::template_repo::list(&self.conn)
    }

    pub fn delete_template(&self, id: &str) -> Result<()> {
        repo::template_repo::delete(&self.conn, id)
    }

    pub fn add_template_item(&self, input: AddTemplateItemInput) -> Result<TemplateItem> {
        repo::template_repo::get_by_id(&self.conn, &input.template_id)?;

        if let Some(ref parent_id) = input.parent_item_id {
            let parent = repo::template_repo::get_item_by_id(&self.conn, parent_id)?;
            if parent.template_id != input.template_id {
                return Err(AppError::Validation(
                    "Parent item does not belong to this template".into(),
                ));
            }
        }

        let id = uuid::Uuid::new_v4().to_string();
        let priority = input.priority.as_deref().unwrap_or("none");
        validate_priority(priority)?;

        let tags_json = input
            .tags
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;
        let cf_json = input
            .custom_fields
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        repo::template_repo::insert_item(
            &self.conn,
            &id,
            &input.template_id,
            input.parent_item_id.as_deref(),
            &input.title,
            input.description.as_deref(),
            input.relative_due_offset_days,
            priority,
            tags_json.as_deref(),
            input.notes.as_deref(),
            cf_json.as_deref(),
        )?;

        repo::template_repo::get_item_by_id(&self.conn, &id)
    }

    pub fn activate_template(&self, template_id: &str, base_date: &str) -> Result<Vec<Task>> {
        let tpl = self.get_template(template_id)?;
        let items = tpl.items.unwrap_or_default();

        if items.is_empty() {
            return Err(AppError::Validation("Template has no items".into()));
        }

        let base = normalize_date(base_date)?;
        let base_naive = chrono::NaiveDate::parse_from_str(
            base.split('T').next().unwrap_or(&base),
            "%Y-%m-%d",
        )
        .map_err(|_| AppError::Validation(format!("Invalid base date: {base_date}")))?;

        let group_id = tpl.group.as_ref().map(|g| g.id.clone());

        let sorted_items = topo_sort_items(&items);

        let mut item_to_task: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let mut created_tasks = Vec::new();

        for item in &sorted_items {
            let task_id = uuid::Uuid::new_v4().to_string();

            let due_at = item.relative_due_offset_days.map(|offset| {
                let due_date = base_naive + chrono::Duration::days(offset as i64);
                format!("{}T00:00:00Z", due_date.format("%Y-%m-%d"))
            });

            let parent_task_id = item
                .parent_item_id
                .as_ref()
                .and_then(|pid| item_to_task.get(pid))
                .cloned();

            let tags_json = item
                .tags
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?;
            let cf_json = item
                .custom_fields
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?;

            repo::task_repo::insert(
                &self.conn,
                &task_id,
                &item.title,
                item.description.as_deref(),
                parent_task_id.as_deref(),
                group_id.as_deref(),
                &item.priority,
                tags_json.as_deref(),
                item.notes.as_deref(),
                None,
                cf_json.as_deref(),
                due_at.as_deref(),
            )?;

            let history_id = uuid::Uuid::new_v4().to_string();
            let now = self.now_str();
            repo::history_repo::insert(&self.conn, &history_id, &task_id, "created", None, &now)?;

            item_to_task.insert(item.id.clone(), task_id.clone());

            let task = self.get_task(&task_id)?;
            created_tasks.push(task);
        }

        Ok(created_tasks)
    }

    pub fn resolve_template_id(&self, prefix: &str) -> Result<String> {
        let ids = repo::template_repo::find_ids_by_prefix(&self.conn, prefix)?;
        if ids.is_empty() {
            return Err(AppError::NotFound(format!(
                "No template found with prefix '{prefix}'"
            )));
        }
        if ids.len() > 1 {
            return Err(AppError::AmbiguousId(format!(
                "Prefix '{prefix}' matches {} templates",
                ids.len()
            )));
        }
        Ok(ids.into_iter().next().unwrap_or_default())
    }

    // ── Settings ─────────────────────────────────────────────────────

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        repo::settings_repo::get(&self.conn, key)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        repo::settings_repo::set(&self.conn, key, value)
    }

    pub fn list_settings(&self) -> Result<HashMap<String, String>> {
        let mut settings = repo::settings_repo::list(&self.conn)?;
        settings.retain(|k, _| !k.starts_with('_'));
        Ok(settings)
    }

    // ── Export ─────────────────────────────────────────────────────────

    pub fn export_json(&self) -> Result<serde_json::Value> {
        let now = self.overdue_now_str();
        let all_filter = TaskFilter {
            include_all: true,
            ..Default::default()
        };
        let tasks = repo::task_repo::list(&self.conn, &all_filter, &now)?;
        let groups = repo::group_repo::list(&self.conn)?;
        let history = repo::history_repo::list_filtered(
            &self.conn,
            &HistoryFilter::default(),
        )?;
        let settings = self.list_settings()?;

        Ok(serde_json::json!({
            "tasks": tasks,
            "groups": groups,
            "history": history,
            "settings": settings,
        }))
    }

    pub fn export_ical(&self) -> Result<String> {
        let now = self.overdue_now_str();
        let filter = TaskFilter {
            include_all: true,
            ..Default::default()
        };
        let tasks = repo::task_repo::list(&self.conn, &filter, &now)?;

        let mut lines = Vec::new();
        lines.push("BEGIN:VCALENDAR".into());
        lines.push("VERSION:2.0".into());
        lines.push("PRODID:-//Ultra Todo//EN".into());

        for task in &tasks {
            lines.push("BEGIN:VTODO".into());
            lines.push(format!("UID:{}", task.id));
            lines.push(format!("SUMMARY:{}", ical_escape(&task.title)));

            if let Some(ref desc) = task.description {
                lines.push(format!("DESCRIPTION:{}", ical_escape(desc)));
            }

            if let Some(ref due) = task.due_at {
                if let Some(ical_dt) = to_ical_datetime(due) {
                    lines.push(format!("DUE:{ical_dt}"));
                }
            }

            let ical_status = match task.status.as_str() {
                "completed" => "COMPLETED",
                "cancelled" => "CANCELLED",
                _ => "NEEDS-ACTION",
            };
            lines.push(format!("STATUS:{ical_status}"));

            let ical_priority = match task.priority.as_str() {
                "urgent" => "1",
                "high" => "3",
                "medium" => "5",
                "low" => "7",
                _ => "0",
            };
            lines.push(format!("PRIORITY:{ical_priority}"));

            if let Some(ical_dt) = to_ical_datetime(&task.created_at) {
                lines.push(format!("CREATED:{ical_dt}"));
            }

            if let Some(ref completed_at) = task.completed_at {
                if let Some(ical_dt) = to_ical_datetime(completed_at) {
                    lines.push(format!("COMPLETED:{ical_dt}"));
                }
            }

            lines.push("END:VTODO".into());
        }

        lines.push("END:VCALENDAR".into());
        Ok(lines.join("\r\n"))
    }

    // ── Internal helpers ─────────────────────────────────────────────

    fn save_undo_state(&self, state: &UndoState) -> Result<()> {
        let json = serde_json::to_string(state)?;
        repo::settings_repo::set(&self.conn, "_undo_state", &json)
    }
}

fn ensure_pending(task: &Task) -> Result<()> {
    if task.status != "pending" {
        return Err(AppError::InvalidState(format!(
            "Task is already '{}'. Only pending tasks can be transitioned.",
            task.status
        )));
    }
    Ok(())
}

fn compute_duration_minutes(original_due: &str, new_due: &str) -> i64 {
    let parse = |s: &str| -> Option<chrono::DateTime<chrono::Utc>> {
        chrono::DateTime::parse_from_rfc3339(s)
            .map(|dt| dt.with_timezone(&chrono::Utc))
            .ok()
    };
    match (parse(original_due), parse(new_due)) {
        (Some(orig), Some(new)) => (new - orig).num_minutes(),
        _ => 0,
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct UndoState {
    action: String,
    task_id: String,
    previous_status: String,
    previous_completed_at: Option<String>,
    previous_due_at: Option<String>,
    previous_postpone_count: Option<i32>,
    previous_total_postpone_minutes: Option<i64>,
}

fn calculate_next_simple_due(from: &str, value: u32, unit: &str) -> Option<String> {
    let dt = parse_date_to_utc(from)?;
    let next = add_interval(dt, value, unit)?;
    Some(next.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn calculate_next_fixed_due(anchor: &str, current_due: &str, value: u32, unit: &str) -> Option<String> {
    let anchor_dt = parse_date_to_utc(anchor)?;
    let current_dt = parse_date_to_utc(current_due)?;

    let mut candidate = anchor_dt;
    let mut n = 0u32;
    loop {
        if candidate > current_dt {
            return Some(candidate.to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
        }
        n += 1;
        candidate = add_interval(anchor_dt, value * n, unit)?;
        if n > 10000 {
            return None;
        }
    }
}

fn parse_date_to_utc(s: &str) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&chrono::Utc))
        .ok()
        .or_else(|| {
            chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .ok()?
                .and_hms_opt(0, 0, 0)?
                .and_local_timezone(chrono::Utc)
                .single()
        })
}

fn day_abbr_to_weekday(d: &str) -> Option<chrono::Weekday> {
    match d {
        "mon" => Some(chrono::Weekday::Mon),
        "tue" => Some(chrono::Weekday::Tue),
        "wed" => Some(chrono::Weekday::Wed),
        "thu" => Some(chrono::Weekday::Thu),
        "fri" => Some(chrono::Weekday::Fri),
        "sat" => Some(chrono::Weekday::Sat),
        "sun" => Some(chrono::Weekday::Sun),
        _ => None,
    }
}

fn calculate_next_weekly_on_days(current_due: &str, days: &[String]) -> Option<String> {
    use chrono::Datelike;
    let dt = parse_date_to_utc(current_due)?;
    let current_weekday = dt.weekday();

    let weekdays: Vec<chrono::Weekday> = days.iter().filter_map(|d| day_abbr_to_weekday(d)).collect();
    if weekdays.is_empty() {
        return None;
    }

    let current_num = current_weekday.num_days_from_monday();
    let mut best_offset = 8u32; // larger than any possible offset in a week

    for &wd in &weekdays {
        let wd_num = wd.num_days_from_monday();
        let offset = if wd_num > current_num {
            wd_num - current_num
        } else {
            7 - current_num + wd_num
        };
        if offset < best_offset {
            best_offset = offset;
        }
    }

    let next = dt + chrono::Duration::days(best_offset as i64);
    Some(next.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn calculate_next_monthly_on_day(current_due: &str, target_day: u32) -> Option<String> {
    use chrono::Datelike;
    let dt = parse_date_to_utc(current_due)?;

    let (mut year, mut month) = (dt.year(), dt.month());
    month += 1;
    if month > 12 {
        month = 1;
        year += 1;
    }

    let max_day = days_in_month(year, month);
    let day = target_day.min(max_day);
    let next = chrono::NaiveDate::from_ymd_opt(year, month, day)?
        .and_hms_opt(0, 0, 0)?
        .and_local_timezone(chrono::Utc)
        .single()?;
    Some(next.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn calculate_next_monthly_nth_weekday(current_due: &str, nth: &str, weekday: &str) -> Option<String> {
    use chrono::Datelike;
    let dt = parse_date_to_utc(current_due)?;
    let target_wd = day_abbr_to_weekday(weekday)?;

    let (mut year, mut month) = (dt.year(), dt.month());
    month += 1;
    if month > 12 {
        month = 1;
        year += 1;
    }

    let date = find_nth_weekday_in_month(year, month, target_wd, nth)?;
    let next = date
        .and_hms_opt(0, 0, 0)?
        .and_local_timezone(chrono::Utc)
        .single()?;
    Some(next.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

fn find_nth_weekday_in_month(
    year: i32,
    month: u32,
    weekday: chrono::Weekday,
    nth: &str,
) -> Option<chrono::NaiveDate> {
    use chrono::Datelike;

    if nth == "last" {
        let max_day = days_in_month(year, month);
        let last_date = chrono::NaiveDate::from_ymd_opt(year, month, max_day)?;
        let last_wd = last_date.weekday();
        let diff = (last_wd.num_days_from_monday() as i32
            - weekday.num_days_from_monday() as i32
            + 7)
            % 7;
        return last_date.checked_sub_signed(chrono::Duration::days(diff as i64));
    }

    let n = match nth {
        "first" => 1u32,
        "second" => 2,
        "third" => 3,
        "fourth" => 4,
        _ => return None,
    };

    let first = chrono::NaiveDate::from_ymd_opt(year, month, 1)?;
    let first_wd = first.weekday();
    let days_ahead = (weekday.num_days_from_monday() as i32
        - first_wd.num_days_from_monday() as i32
        + 7)
        % 7;
    let target_day = 1 + days_ahead as u32 + (n - 1) * 7;

    if target_day > days_in_month(year, month) {
        return None;
    }
    chrono::NaiveDate::from_ymd_opt(year, month, target_day)
}

fn calculate_next_yearly_lunar(
    current_due: &str,
    lunar_month: u32,
    lunar_day: u32,
    leap_month: bool,
) -> Option<String> {
    use chrono::Datelike;
    use chinese_lunisolar_calendar::LunisolarDate;

    let dt = parse_date_to_utc(current_due)?;
    let current_year = dt.year();

    for year_offset in 1..=5 {
        let target_year = (current_year + year_offset) as u16;

        let date = if leap_month {
            LunisolarDate::from_ymd(target_year, lunar_month as u8, true, lunar_day as u8)
                .ok()
                .or_else(|| {
                    LunisolarDate::from_ymd(target_year, lunar_month as u8, false, lunar_day as u8).ok()
                })
        } else {
            LunisolarDate::from_ymd(target_year, lunar_month as u8, false, lunar_day as u8).ok()
        };

        if let Some(lunisolar) = date {
            let naive = lunisolar.to_naive_date();
            let next = naive
                .and_hms_opt(0, 0, 0)?
                .and_local_timezone(chrono::Utc)
                .single()?;
            return Some(next.to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
        }
    }
    None
}

fn add_interval(
    dt: chrono::DateTime<chrono::Utc>,
    value: u32,
    unit: &str,
) -> Option<chrono::DateTime<chrono::Utc>> {
    use chrono::{Datelike, Months, NaiveDate, Timelike};
    match unit {
        "day" => Some(dt + chrono::Duration::days(value as i64)),
        "week" => Some(dt + chrono::Duration::weeks(value as i64)),
        "month" => {
            let new_dt = dt.checked_add_months(Months::new(value))?;
            Some(new_dt)
        }
        "year" => {
            let target_year = dt.year() + value as i32;
            let day = dt.day().min(
                days_in_month(target_year, dt.month()),
            );
            let new_date = NaiveDate::from_ymd_opt(target_year, dt.month(), day)?;
            let new_dt = new_date.and_hms_opt(
                dt.hour(), dt.minute(), dt.second(),
            )?;
            Some(new_dt.and_utc())
        }
        _ => None,
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    use chrono::{Datelike, NaiveDate};
    if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .and_then(|d| d.pred_opt())
    .map(|d| d.day())
    .unwrap_or(28)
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

fn ical_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

fn to_ical_datetime(iso: &str) -> Option<String> {
    chrono::DateTime::parse_from_rfc3339(iso)
        .ok()
        .map(|dt| dt.format("%Y%m%dT%H%M%SZ").to_string())
}

fn topo_sort_items(items: &[TemplateItem]) -> Vec<&TemplateItem> {
    let ids: std::collections::HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
    let mut sorted: Vec<&TemplateItem> = Vec::with_capacity(items.len());
    let mut placed: std::collections::HashSet<&str> = std::collections::HashSet::new();

    // Roots first (no parent or parent not in this template)
    let (roots, rest): (Vec<_>, Vec<_>) = items.iter().partition(|i| {
        i.parent_item_id
            .as_ref()
            .is_none_or(|pid| !ids.contains(pid.as_str()))
    });

    for r in &roots {
        sorted.push(r);
        placed.insert(&r.id);
    }

    let mut remaining: Vec<&TemplateItem> = rest;
    let max_passes = remaining.len() + 1;
    for _ in 0..max_passes {
        if remaining.is_empty() {
            break;
        }
        let mut next_remaining = Vec::new();
        for item in remaining {
            if item
                .parent_item_id
                .as_ref()
                .is_none_or(|pid| placed.contains(pid.as_str()))
            {
                sorted.push(item);
                placed.insert(&item.id);
            } else {
                next_remaining.push(item);
            }
        }
        remaining = next_remaining;
    }

    // Append any remaining (shouldn't happen with valid data)
    for item in remaining {
        sorted.push(item);
    }

    sorted
}

#[cfg(test)]
mod tests;
