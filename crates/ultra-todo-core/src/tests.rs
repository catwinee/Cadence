use std::collections::HashMap;

use crate::error::AppError;
use crate::models::*;
use crate::App;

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

mod task_create {
    use super::*;

    #[test]
    fn minimal() {
        let app = app();
        let t = create_task(&app, "Buy milk");
        assert_eq!(t.title, "Buy milk");
        assert_eq!(t.status, "pending");
        assert_eq!(t.priority, "none");
        assert_eq!(t.postpone_count, 0);
        assert_eq!(t.total_postpone_minutes, 0);
        assert!(!t.is_overdue);
        assert!(t.completed_at.is_none());
        assert!(t.due_at.is_none());
    }

    #[test]
    fn defaults_to_ungrouped() {
        let app = app();
        let t = create_task(&app, "No group");
        assert_eq!(t.group.as_ref().unwrap().name, "Ungrouped");
    }

    #[test]
    fn with_all_fields() {
        let app = app();
        let mut cf = HashMap::new();
        cf.insert("store".into(), "Costco".into());

        let t = app
            .create_task(CreateTaskInput {
                title: "Buy groceries".into(),
                description: Some("Weekly shopping".into()),
                due_at: Some("2026-04-15".into()),
                priority: Some("high".into()),
                tags: Some(vec!["shopping".into(), "food".into()]),
                notes: Some("Check fridge first".into()),
                external_url: Some("https://example.com".into()),
                custom_fields: Some(cf),
                ..Default::default()
            })
            .unwrap();

        assert_eq!(t.title, "Buy groceries");
        assert_eq!(t.description.as_deref(), Some("Weekly shopping"));
        assert_eq!(t.priority, "high");
        assert_eq!(t.status, "pending");
        assert_eq!(t.due_at.as_deref(), Some("2026-04-15T00:00:00Z"));
        assert_eq!(t.notes.as_deref(), Some("Check fridge first"));
        assert_eq!(t.external_url.as_deref(), Some("https://example.com"));

        let tags = t.tags.unwrap();
        assert!(tags.contains(&"shopping".to_string()));
        assert!(tags.contains(&"food".to_string()));

        let cf = t.custom_fields.unwrap();
        assert_eq!(cf.get("store").unwrap(), "Costco");
    }

    #[test]
    fn with_group() {
        let app = app();
        create_group(&app, "Health", "#4A90D9");
        let t = app
            .create_task(CreateTaskInput {
                title: "Eye exam".into(),
                group_name: Some("Health".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(t.group.as_ref().unwrap().name, "Health");
        assert_eq!(t.group.as_ref().unwrap().color, "#4A90D9");
    }

    #[test]
    fn empty_title_rejected() {
        let app = app();
        let err = app
            .create_task(CreateTaskInput {
                title: "  ".into(),
                ..Default::default()
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn invalid_priority_rejected() {
        let app = app();
        let err = app
            .create_task(CreateTaskInput {
                title: "Test".into(),
                priority: Some("super-high".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn all_valid_priorities_accepted() {
        let app = app();
        for p in &["none", "low", "medium", "high", "urgent"] {
            let t = app
                .create_task(CreateTaskInput {
                    title: format!("Priority {p}"),
                    priority: Some(p.to_string()),
                    ..Default::default()
                })
                .unwrap();
            assert_eq!(t.priority, *p);
        }
    }

    #[test]
    fn nonexistent_group_rejected() {
        let app = app();
        let err = app
            .create_task(CreateTaskInput {
                title: "Test".into(),
                group_name: Some("NoSuchGroup".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn invalid_date_rejected() {
        let app = app();
        let err = app
            .create_task(CreateTaskInput {
                title: "Test".into(),
                due_at: Some("not-a-date".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn uuid_is_unique() {
        let app = app();
        let t1 = create_task(&app, "A");
        let t2 = create_task(&app, "B");
        assert_ne!(t1.id, t2.id);
    }
}

mod task_read {
    use super::*;

    #[test]
    fn get_by_id() {
        let app = app();
        let created = create_task(&app, "Find me");
        let fetched = app.get_task(&created.id).unwrap();
        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.title, "Find me");
    }

    #[test]
    fn not_found() {
        let app = app();
        let err = app.get_task("nonexistent-id").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
        assert_eq!(err.error_code(), "NOT_FOUND");
    }
}

mod task_update {
    use super::*;

    #[test]
    fn update_title() {
        let app = app();
        let t = create_task(&app, "Old title");
        let updated = app
            .update_task(
                &t.id,
                UpdateTaskInput {
                    title: Some("New title".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.title, "New title");
    }

    #[test]
    fn update_priority() {
        let app = app();
        let t = create_task(&app, "Test");
        let updated = app
            .update_task(
                &t.id,
                UpdateTaskInput {
                    priority: Some("urgent".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.priority, "urgent");
    }

    #[test]
    fn update_multiple_fields() {
        let app = app();
        let t = create_task(&app, "Multi");
        let updated = app
            .update_task(
                &t.id,
                UpdateTaskInput {
                    title: Some("Updated".into()),
                    priority: Some("high".into()),
                    notes: Some("New notes".into()),
                    due_at: Some("2026-06-01".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.title, "Updated");
        assert_eq!(updated.priority, "high");
        assert_eq!(updated.notes.as_deref(), Some("New notes"));
        assert_eq!(updated.due_at.as_deref(), Some("2026-06-01T00:00:00Z"));
    }

    #[test]
    fn custom_fields_merge_not_replace() {
        let app = app();
        let mut cf = HashMap::new();
        cf.insert("key1".into(), "val1".into());
        let t = app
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
                &t.id,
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
    fn custom_fields_overwrite_existing_key() {
        let app = app();
        let mut cf = HashMap::new();
        cf.insert("key".into(), "old".into());
        let t = app
            .create_task(CreateTaskInput {
                title: "CF overwrite".into(),
                custom_fields: Some(cf),
                ..Default::default()
            })
            .unwrap();

        let mut new_cf = HashMap::new();
        new_cf.insert("key".into(), "new".into());
        let updated = app
            .update_task(
                &t.id,
                UpdateTaskInput {
                    custom_fields: Some(new_cf),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.custom_fields.unwrap().get("key").unwrap(), "new");
    }

    #[test]
    fn change_group() {
        let app = app();
        create_group(&app, "A", "#111111");
        create_group(&app, "B", "#222222");
        let t = app
            .create_task(CreateTaskInput {
                title: "Move me".into(),
                group_name: Some("A".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(t.group.as_ref().unwrap().name, "A");

        let updated = app
            .update_task(
                &t.id,
                UpdateTaskInput {
                    group_name: Some("B".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.group.as_ref().unwrap().name, "B");
    }

    #[test]
    fn empty_title_rejected() {
        let app = app();
        let t = create_task(&app, "Valid");
        let err = app
            .update_task(
                &t.id,
                UpdateTaskInput {
                    title: Some("".into()),
                    ..Default::default()
                },
            )
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn nonexistent_task_rejected() {
        let app = app();
        let err = app
            .update_task(
                "no-such-id",
                UpdateTaskInput {
                    title: Some("X".into()),
                    ..Default::default()
                },
            )
            .unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }
}

mod task_delete {
    use super::*;

    #[test]
    fn delete_returns_info() {
        let app = app();
        let t = create_task(&app, "Delete me");
        let result = app.delete_task(&t.id).unwrap();
        assert!(result.deleted);
        assert_eq!(result.title, "Delete me");
        assert_eq!(result.id, t.id);
    }

    #[test]
    fn deleted_task_gone() {
        let app = app();
        let t = create_task(&app, "Gone");
        app.delete_task(&t.id).unwrap();
        assert!(matches!(
            app.get_task(&t.id).unwrap_err(),
            AppError::NotFound(_)
        ));
    }

    #[test]
    fn delete_nonexistent_fails() {
        let app = app();
        let err = app.delete_task("no-such-id").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn delete_reduces_list_count() {
        let app = app();
        create_task(&app, "Keep");
        let t = create_task(&app, "Remove");
        assert_eq!(app.list_tasks(TaskFilter::default()).unwrap().len(), 2);

        app.delete_task(&t.id).unwrap();
        assert_eq!(app.list_tasks(TaskFilter::default()).unwrap().len(), 1);
    }
}

mod task_list {
    use super::*;

    #[test]
    fn default_returns_pending_only() {
        let app = app();
        create_task(&app, "A");
        create_task(&app, "B");
        let tasks = app.list_tasks(TaskFilter::default()).unwrap();
        assert_eq!(tasks.len(), 2);
        assert!(tasks.iter().all(|t| t.status == "pending"));
    }

    #[test]
    fn sort_by_due() {
        let app = app();
        create_task_with_due(&app, "Later", "2026-12-01");
        create_task_with_due(&app, "Sooner", "2026-04-01");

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
    fn sort_by_priority() {
        let app = app();
        for (title, prio) in [("Low", "low"), ("Urgent", "urgent"), ("Medium", "medium")] {
            app.create_task(CreateTaskInput {
                title: title.into(),
                priority: Some(prio.into()),
                due_at: Some("2099-01-01".into()),
                ..Default::default()
            })
            .unwrap();
        }

        let tasks = app
            .list_tasks(TaskFilter {
                sort_by: Some("priority".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks[0].title, "Urgent");
        assert_eq!(tasks[1].title, "Medium");
        assert_eq!(tasks[2].title, "Low");
    }

    #[test]
    fn filter_by_group() {
        let app = app();
        create_group(&app, "Health", "#FF0000");
        app.create_task(CreateTaskInput {
            title: "Eye exam".into(),
            group_name: Some("Health".into()),
            ..Default::default()
        })
        .unwrap();
        create_task(&app, "Buy milk");

        let tasks = app
            .list_tasks(TaskFilter {
                group: Some("Health".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Eye exam");
    }

    #[test]
    fn filter_by_priority() {
        let app = app();
        app.create_task(CreateTaskInput {
            title: "High".into(),
            priority: Some("high".into()),
            ..Default::default()
        })
        .unwrap();
        create_task(&app, "None");

        let tasks = app
            .list_tasks(TaskFilter {
                priority: Some("high".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "High");
    }

    #[test]
    fn filter_by_tag() {
        let app = app();
        app.create_task(CreateTaskInput {
            title: "Tagged".into(),
            tags: Some(vec!["health".into()]),
            ..Default::default()
        })
        .unwrap();
        create_task(&app, "Untagged");

        let tasks = app
            .list_tasks(TaskFilter {
                tag: Some("health".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Tagged");
    }

    #[test]
    fn filter_due_before() {
        let app = app();
        create_task_with_due(&app, "Early", "2026-03-01");
        create_task_with_due(&app, "Late", "2026-12-01");

        let tasks = app
            .list_tasks(TaskFilter {
                due_before: Some("2026-06-01T00:00:00Z".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Early");
    }

    #[test]
    fn filter_due_after() {
        let app = app();
        create_task_with_due(&app, "Early", "2026-03-01");
        create_task_with_due(&app, "Late", "2026-12-01");

        let tasks = app
            .list_tasks(TaskFilter {
                due_after: Some("2026-06-01T00:00:00Z".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Late");
    }

    #[test]
    fn empty_list() {
        let app = app();
        let tasks = app.list_tasks(TaskFilter::default()).unwrap();
        assert!(tasks.is_empty());
    }
}

mod overdue {
    use super::*;

    #[test]
    fn past_due_is_overdue() {
        let app = app();
        let t = create_task_with_due(&app, "Past due", "2020-01-01");
        assert!(t.is_overdue);
        assert_eq!(t.status, "pending");
    }

    #[test]
    fn future_due_not_overdue() {
        let app = app();
        let t = create_task_with_due(&app, "Future", "2099-12-31");
        assert!(!t.is_overdue);
    }

    #[test]
    fn no_due_date_not_overdue() {
        let app = app();
        let t = create_task(&app, "No due");
        assert!(!t.is_overdue);
    }

    #[test]
    fn filter_overdue_only() {
        let app = app();
        create_task_with_due(&app, "Overdue", "2020-01-01");
        create_task_with_due(&app, "On time", "2099-12-31");
        create_task(&app, "No due");

        let tasks = app
            .list_tasks(TaskFilter {
                overdue_only: true,
                ..Default::default()
            })
            .unwrap();
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Overdue");
        assert!(tasks[0].is_overdue);
    }

    #[test]
    fn overdue_sorts_before_non_overdue() {
        let app = app();
        create_task_with_due(&app, "Future", "2099-12-31");
        create_task_with_due(&app, "Overdue", "2020-01-01");

        let tasks = app.list_tasks(TaskFilter::default()).unwrap();
        assert!(tasks[0].is_overdue);
        assert_eq!(tasks[0].title, "Overdue");
        assert!(!tasks[1].is_overdue);
    }

    #[test]
    fn overdue_is_computed_not_stored() {
        let app = app();
        let t = create_task_with_due(&app, "Past", "2020-01-01");
        assert_eq!(t.status, "pending");
        assert!(t.is_overdue);
    }
}

mod groups {
    use super::*;

    #[test]
    fn create_returns_fields() {
        let app = app();
        let g = super::create_group(&app, "Health", "#4A90D9");
        assert_eq!(g.name, "Health");
        assert_eq!(g.color, "#4A90D9");
        assert!(!g.id.is_empty());
    }

    #[test]
    fn list_includes_ungrouped_and_custom() {
        let app = app();
        create_group(&app, "Health", "#4A90D9");
        create_group(&app, "Household", "#7ED321");
        let groups = app.list_groups().unwrap();
        assert!(groups.len() >= 3);
        assert!(groups.iter().any(|g| g.name == "Ungrouped"));
        assert!(groups.iter().any(|g| g.name == "Health"));
        assert!(groups.iter().any(|g| g.name == "Household"));
    }

    #[test]
    fn update_group_color() {
        let app = app();
        let g = create_group(&app, "Health", "#4A90D9");
        let updated = app
            .update_group(
                &g.id,
                UpdateGroupInput {
                    color: Some("#FF5733".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.color, "#FF5733");
        assert_eq!(updated.name, "Health");
    }

    #[test]
    fn update_group_name() {
        let app = app();
        let g = create_group(&app, "Old", "#000");
        let updated = app
            .update_group(
                &g.id,
                UpdateGroupInput {
                    name: Some("New".into()),
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(updated.name, "New");
    }

    #[test]
    fn delete_group_moves_tasks_to_ungrouped() {
        let app = app();
        let g = create_group(&app, "Temp", "#000");
        let t = app
            .create_task(CreateTaskInput {
                title: "Orphan".into(),
                group_name: Some("Temp".into()),
                ..Default::default()
            })
            .unwrap();

        app.delete_group(&g.id).unwrap();

        let updated = app.get_task(&t.id).unwrap();
        assert_eq!(updated.group.as_ref().unwrap().name, "Ungrouped");
    }

    #[test]
    fn cannot_delete_ungrouped() {
        let app = app();
        let groups = app.list_groups().unwrap();
        let ungrouped = groups.iter().find(|g| g.name == "Ungrouped").unwrap();
        let err = app.delete_group(&ungrouped.id).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn duplicate_name_rejected() {
        let app = app();
        create_group(&app, "Health", "#000");
        let err = app
            .create_group(CreateGroupInput {
                name: "Health".into(),
                color: "#FFF".into(),
                icon: None,
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Database(_)));
    }

    #[test]
    fn task_group_shows_in_task_json() {
        let app = app();
        create_group(&app, "Health", "#4A90D9");
        let t = app
            .create_task(CreateTaskInput {
                title: "Check".into(),
                group_name: Some("Health".into()),
                ..Default::default()
            })
            .unwrap();

        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(json["group"]["name"], "Health");
        assert_eq!(json["group"]["color"], "#4A90D9");
    }
}

mod settings {
    use super::*;

    #[test]
    fn get_existing() {
        let app = app();
        let v = app.get_setting("day_start_hour").unwrap();
        assert_eq!(v, Some("0".to_string()));
    }

    #[test]
    fn get_nonexistent_returns_none() {
        let app = app();
        let v = app.get_setting("does_not_exist").unwrap();
        assert!(v.is_none());
    }

    #[test]
    fn set_overrides_value() {
        let app = app();
        app.set_setting("day_start_hour", "4").unwrap();
        assert_eq!(
            app.get_setting("day_start_hour").unwrap(),
            Some("4".to_string())
        );
    }

    #[test]
    fn set_creates_new_key() {
        let app = app();
        app.set_setting("custom_key", "custom_value").unwrap();
        assert_eq!(
            app.get_setting("custom_key").unwrap(),
            Some("custom_value".to_string())
        );
    }

    #[test]
    fn list_returns_all() {
        let app = app();
        app.set_setting("extra", "value").unwrap();
        let s = app.list_settings().unwrap();
        assert!(s.len() >= 3);
        assert_eq!(s.get("extra").unwrap(), "value");
    }
}

mod date_normalization {
    use super::*;

    #[test]
    fn yyyy_mm_dd_becomes_utc_midnight() {
        let app = app();
        let t = create_task_with_due(&app, "D", "2026-04-15");
        assert_eq!(t.due_at.as_deref(), Some("2026-04-15T00:00:00Z"));
    }

    #[test]
    fn iso8601_with_timezone_preserved() {
        let app = app();
        let t = create_task_with_due(&app, "D", "2026-04-15T10:30:00Z");
        assert_eq!(t.due_at.as_deref(), Some("2026-04-15T10:30:00Z"));
    }

    #[test]
    fn invalid_string_rejected() {
        let app = app();
        let err = app
            .create_task(CreateTaskInput {
                title: "Bad".into(),
                due_at: Some("not-a-date".into()),
                ..Default::default()
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn empty_date_not_rejected() {
        let app = app();
        let t = app
            .create_task(CreateTaskInput {
                title: "No date".into(),
                due_at: None,
                ..Default::default()
            })
            .unwrap();
        assert!(t.due_at.is_none());
    }
}

mod error_codes {
    use super::*;

    #[test]
    fn not_found_code() {
        let app = app();
        let err = app.get_task("x").unwrap_err();
        assert_eq!(err.error_code(), "NOT_FOUND");
    }

    #[test]
    fn validation_code() {
        let app = app();
        let err = app
            .create_task(CreateTaskInput {
                title: "".into(),
                ..Default::default()
            })
            .unwrap_err();
        assert_eq!(err.error_code(), "VALIDATION");
    }
}

mod json_serialization {
    use super::*;

    #[test]
    fn task_roundtrips_through_json() {
        let app = app();
        let t = create_task_with_due(&app, "Serialize me", "2026-05-01");
        let json_str = serde_json::to_string(&t).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();

        assert_eq!(parsed["title"], "Serialize me");
        assert_eq!(parsed["status"], "pending");
        assert_eq!(parsed["due_at"], "2026-05-01T00:00:00Z");
        assert_eq!(parsed["is_overdue"], false);
        assert!(parsed["group"].is_object());
        assert_eq!(parsed["group"]["name"], "Ungrouped");
    }

    #[test]
    fn delete_result_serializes() {
        let app = app();
        let t = create_task(&app, "Del");
        let result = app.delete_task(&t.id).unwrap();
        let json_str = serde_json::to_string(&result).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed["deleted"], true);
        assert_eq!(parsed["title"], "Del");
    }

    #[test]
    fn group_serializes() {
        let app = app();
        let g = create_group(&app, "Test", "#ABC");
        let json_str = serde_json::to_string(&g).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert_eq!(parsed["name"], "Test");
        assert_eq!(parsed["color"], "#ABC");
    }
}
