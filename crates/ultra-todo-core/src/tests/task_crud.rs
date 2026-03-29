use std::collections::HashMap;

use super::*;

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
        let result = app.delete_task(&t.id, true).unwrap();
        assert!(result.deleted);
        assert_eq!(result.title, "Delete me");
        assert_eq!(result.id, t.id);
    }

    #[test]
    fn deleted_task_gone() {
        let app = app();
        let t = create_task(&app, "Gone");
        app.delete_task(&t.id, true).unwrap();
        assert!(matches!(
            app.get_task(&t.id).unwrap_err(),
            AppError::NotFound(_)
        ));
    }

    #[test]
    fn delete_nonexistent_fails() {
        let app = app();
        let err = app.delete_task("no-such-id", true).unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn delete_reduces_list_count() {
        let app = app();
        create_task(&app, "Keep");
        let t = create_task(&app, "Remove");
        assert_eq!(app.list_tasks(TaskFilter::default()).unwrap().len(), 2);

        app.delete_task(&t.id, true).unwrap();
        assert_eq!(app.list_tasks(TaskFilter::default()).unwrap().len(), 1);
    }
}
