use std::collections::HashMap;

use crate::models::*;
use crate::App;

fn app() -> App {
    App::new_in_memory().expect("Failed to create in-memory app")
}

// ── Seeding ──────────────────────────────────────────────────────────────

#[test]
fn test_ungrouped_group_exists() {
    let app = app();
    let groups = app.list_groups().unwrap();
    assert!(groups.iter().any(|g| g.name == "Ungrouped"));
}

#[test]
fn test_default_settings_seeded() {
    let app = app();
    let settings = app.list_settings().unwrap();
    assert_eq!(settings.get("day_start_hour").unwrap(), "0");
    assert_eq!(settings.get("default_list_sort").unwrap(), "due");
}

// ── Task CRUD ────────────────────────────────────────────────────────────

#[test]
fn test_create_task_minimal() {
    let app = app();
    let task = app
        .create_task(CreateTaskInput {
            title: "Buy milk".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(task.title, "Buy milk");
    assert_eq!(task.status, "pending");
    assert_eq!(task.priority, "none");
    assert!(task.group.as_ref().unwrap().name == "Ungrouped");
}

#[test]
fn test_create_task_with_all_fields() {
    let app = app();
    let mut cf = HashMap::new();
    cf.insert("store".into(), "Costco".into());

    let task = app
        .create_task(CreateTaskInput {
            title: "Buy groceries".into(),
            due_at: Some("2026-04-15".into()),
            priority: Some("high".into()),
            tags: Some(vec!["shopping".into(), "food".into()]),
            notes: Some("Check fridge first".into()),
            external_url: Some("https://example.com".into()),
            custom_fields: Some(cf),
            ..Default::default()
        })
        .unwrap();

    assert_eq!(task.title, "Buy groceries");
    assert_eq!(task.priority, "high");
    assert_eq!(task.status, "pending");
    assert_eq!(task.due_at.as_deref(), Some("2026-04-15T00:00:00Z"));
    assert_eq!(task.notes.as_deref(), Some("Check fridge first"));
    assert_eq!(
        task.external_url.as_deref(),
        Some("https://example.com")
    );

    let tags = task.tags.unwrap();
    assert!(tags.contains(&"shopping".to_string()));
    assert!(tags.contains(&"food".to_string()));

    let cf = task.custom_fields.unwrap();
    assert_eq!(cf.get("store").unwrap(), "Costco");
}

#[test]
fn test_create_task_empty_title_fails() {
    let app = app();
    let result = app.create_task(CreateTaskInput {
        title: "  ".into(),
        ..Default::default()
    });
    assert!(result.is_err());
}

#[test]
fn test_create_task_invalid_priority_fails() {
    let app = app();
    let result = app.create_task(CreateTaskInput {
        title: "Test".into(),
        priority: Some("super-high".into()),
        ..Default::default()
    });
    assert!(result.is_err());
}

#[test]
fn test_get_task() {
    let app = app();
    let created = app
        .create_task(CreateTaskInput {
            title: "Get me".into(),
            ..Default::default()
        })
        .unwrap();

    let fetched = app.get_task(&created.id).unwrap();
    assert_eq!(fetched.id, created.id);
    assert_eq!(fetched.title, "Get me");
}

#[test]
fn test_get_task_not_found() {
    let app = app();
    let result = app.get_task("nonexistent-id");
    assert!(result.is_err());
}

#[test]
fn test_update_task_title() {
    let app = app();
    let created = app
        .create_task(CreateTaskInput {
            title: "Old title".into(),
            ..Default::default()
        })
        .unwrap();

    let updated = app
        .update_task(
            &created.id,
            UpdateTaskInput {
                title: Some("New title".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(updated.title, "New title");
}

#[test]
fn test_update_task_custom_fields_merge() {
    let app = app();
    let mut cf = HashMap::new();
    cf.insert("key1".into(), "val1".into());
    let created = app
        .create_task(CreateTaskInput {
            title: "CF test".into(),
            custom_fields: Some(cf),
            ..Default::default()
        })
        .unwrap();

    let mut new_cf = HashMap::new();
    new_cf.insert("key2".into(), "val2".into());
    let updated = app
        .update_task(
            &created.id,
            UpdateTaskInput {
                custom_fields: Some(new_cf),
                ..Default::default()
            },
        )
        .unwrap();

    let cf = updated.custom_fields.unwrap();
    assert_eq!(cf.get("key1").unwrap(), "val1");
    assert_eq!(cf.get("key2").unwrap(), "val2");
}

#[test]
fn test_delete_task() {
    let app = app();
    let created = app
        .create_task(CreateTaskInput {
            title: "Delete me".into(),
            ..Default::default()
        })
        .unwrap();

    let result = app.delete_task(&created.id).unwrap();
    assert!(result.deleted);

    assert!(app.get_task(&created.id).is_err());
}

// ── List & Filter ────────────────────────────────────────────────────────

#[test]
fn test_list_tasks_default_pending_only() {
    let app = app();
    app.create_task(CreateTaskInput {
        title: "Task A".into(),
        ..Default::default()
    })
    .unwrap();
    app.create_task(CreateTaskInput {
        title: "Task B".into(),
        ..Default::default()
    })
    .unwrap();

    let tasks = app.list_tasks(TaskFilter::default()).unwrap();
    assert_eq!(tasks.len(), 2);
}

#[test]
fn test_list_tasks_sort_by_due() {
    let app = app();
    app.create_task(CreateTaskInput {
        title: "Later".into(),
        due_at: Some("2026-12-01".into()),
        ..Default::default()
    })
    .unwrap();
    app.create_task(CreateTaskInput {
        title: "Sooner".into(),
        due_at: Some("2026-04-01".into()),
        ..Default::default()
    })
    .unwrap();

    let tasks = app
        .list_tasks(TaskFilter {
            sort_by: Some("due".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(tasks[0].title, "Sooner");
    assert_eq!(tasks[1].title, "Later");
}

#[test]
fn test_list_tasks_filter_by_group() {
    let app = app();
    app.create_group(CreateGroupInput {
        name: "Health".into(),
        color: "#FF0000".into(),
        icon: None,
    })
    .unwrap();

    app.create_task(CreateTaskInput {
        title: "Eye exam".into(),
        group_name: Some("Health".into()),
        ..Default::default()
    })
    .unwrap();
    app.create_task(CreateTaskInput {
        title: "Buy milk".into(),
        ..Default::default()
    })
    .unwrap();

    let tasks = app
        .list_tasks(TaskFilter {
            group: Some("Health".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].title, "Eye exam");
}

// ── Overdue Detection ────────────────────────────────────────────────────

#[test]
fn test_overdue_detection() {
    let app = app();
    let task = app
        .create_task(CreateTaskInput {
            title: "Past due".into(),
            due_at: Some("2020-01-01".into()),
            ..Default::default()
        })
        .unwrap();
    assert!(task.is_overdue);
}

#[test]
fn test_not_overdue_future_task() {
    let app = app();
    let task = app
        .create_task(CreateTaskInput {
            title: "Future task".into(),
            due_at: Some("2099-12-31".into()),
            ..Default::default()
        })
        .unwrap();
    assert!(!task.is_overdue);
}

#[test]
fn test_no_due_date_not_overdue() {
    let app = app();
    let task = app
        .create_task(CreateTaskInput {
            title: "No due".into(),
            ..Default::default()
        })
        .unwrap();
    assert!(!task.is_overdue);
}

#[test]
fn test_list_overdue_only() {
    let app = app();
    app.create_task(CreateTaskInput {
        title: "Overdue".into(),
        due_at: Some("2020-01-01".into()),
        ..Default::default()
    })
    .unwrap();
    app.create_task(CreateTaskInput {
        title: "Not overdue".into(),
        due_at: Some("2099-12-31".into()),
        ..Default::default()
    })
    .unwrap();

    let tasks = app
        .list_tasks(TaskFilter {
            overdue_only: true,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0].title, "Overdue");
}

#[test]
fn test_overdue_sorts_first() {
    let app = app();
    app.create_task(CreateTaskInput {
        title: "Future".into(),
        due_at: Some("2099-12-31".into()),
        ..Default::default()
    })
    .unwrap();
    app.create_task(CreateTaskInput {
        title: "Overdue".into(),
        due_at: Some("2020-01-01".into()),
        ..Default::default()
    })
    .unwrap();

    let tasks = app.list_tasks(TaskFilter::default()).unwrap();
    assert!(tasks[0].is_overdue);
    assert_eq!(tasks[0].title, "Overdue");
}

// ── Settings ─────────────────────────────────────────────────────────────

#[test]
fn test_get_set_setting() {
    let app = app();
    app.set_setting("day_start_hour", "4").unwrap();
    let val = app.get_setting("day_start_hour").unwrap();
    assert_eq!(val, Some("4".to_string()));
}

#[test]
fn test_get_nonexistent_setting() {
    let app = app();
    let val = app.get_setting("does_not_exist").unwrap();
    assert!(val.is_none());
}

// ── Group Operations ─────────────────────────────────────────────────────

#[test]
fn test_create_and_list_groups() {
    let app = app();
    app.create_group(CreateGroupInput {
        name: "Health".into(),
        color: "#4A90D9".into(),
        icon: None,
    })
    .unwrap();
    let groups = app.list_groups().unwrap();
    assert!(groups.len() >= 2); // Ungrouped + Health
}

#[test]
fn test_delete_group_moves_tasks_to_ungrouped() {
    let app = app();
    let group = app
        .create_group(CreateGroupInput {
            name: "Temp".into(),
            color: "#000000".into(),
            icon: None,
        })
        .unwrap();

    let task = app
        .create_task(CreateTaskInput {
            title: "Task in temp".into(),
            group_name: Some("Temp".into()),
            ..Default::default()
        })
        .unwrap();

    app.delete_group(&group.id).unwrap();

    let updated_task = app.get_task(&task.id).unwrap();
    assert_eq!(updated_task.group.as_ref().unwrap().name, "Ungrouped");
}

// ── Date Normalization ───────────────────────────────────────────────────

#[test]
fn test_date_normalization_yyyy_mm_dd() {
    let app = app();
    let task = app
        .create_task(CreateTaskInput {
            title: "Date test".into(),
            due_at: Some("2026-04-15".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(task.due_at.as_deref(), Some("2026-04-15T00:00:00Z"));
}

#[test]
fn test_date_normalization_iso8601() {
    let app = app();
    let task = app
        .create_task(CreateTaskInput {
            title: "Date test".into(),
            due_at: Some("2026-04-15T10:30:00Z".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(task.due_at.as_deref(), Some("2026-04-15T10:30:00Z"));
}

#[test]
fn test_invalid_date_fails() {
    let app = app();
    let result = app.create_task(CreateTaskInput {
        title: "Bad date".into(),
        due_at: Some("not-a-date".into()),
        ..Default::default()
    });
    assert!(result.is_err());
}
