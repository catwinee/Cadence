use crate::error::AppError;
use crate::models::*;
use crate::App;

mod task_crud;
mod task_list;
mod overdue;
mod groups;
mod settings;
mod date_normalization;
mod error_codes;
mod json_serialization;
mod recurrence;
mod state_machine;
mod subtasks;
mod history_stats;
mod templates;
mod export;

fn app() -> App {
    App::new_in_memory().expect("Failed to create in-memory app")
}

fn create_task(app: &App, title: &str) -> Task {
    app.create_task(CreateTaskInput {
        title: title.into(),
        ..Default::default()
    })
    .unwrap()
}

fn create_task_with_due(app: &App, title: &str, due: &str) -> Task {
    app.create_task(CreateTaskInput {
        title: title.into(),
        due_at: Some(due.into()),
        ..Default::default()
    })
    .unwrap()
}

fn create_group(app: &App, name: &str, color: &str) -> TaskGroup {
    app.create_group(CreateGroupInput {
        name: name.into(),
        color: color.into(),
        icon: None,
    })
    .unwrap()
}

mod seeding {
    use super::*;

    #[test]
    fn ungrouped_group_exists_on_init() {
        let app = app();
        let groups = app.list_groups().unwrap();
        let ungrouped = groups.iter().find(|g| g.name == "Ungrouped");
        assert!(ungrouped.is_some());
        assert_eq!(ungrouped.unwrap().color, "#888888");
    }

    #[test]
    fn default_settings_seeded() {
        let app = app();
        let s = app.list_settings().unwrap();
        assert_eq!(s.get("day_start_hour").unwrap(), "0");
        assert_eq!(s.get("default_list_sort").unwrap(), "due");
    }
}
