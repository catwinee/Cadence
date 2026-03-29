use super::*;

mod template_crud {
    use super::*;

    #[test]
    fn create_template() {
        let app = app();
        let tpl = app
            .create_template(CreateTemplateInput {
                name: "Annual Checkup".into(),
                description: Some("Yearly health check".into()),
                group_name: None,
            })
            .unwrap();
        assert_eq!(tpl.name, "Annual Checkup");
        assert!(tpl.description.as_deref() == Some("Yearly health check"));
    }

    #[test]
    fn create_template_with_group() {
        let app = app();
        let group = create_group(&app, "Health", "#00ff00");
        let tpl = app
            .create_template(CreateTemplateInput {
                name: "Health Template".into(),
                description: None,
                group_name: Some("Health".into()),
            })
            .unwrap();
        assert_eq!(tpl.group.as_ref().unwrap().id, group.id);
    }

    #[test]
    fn empty_name_rejected() {
        let app = app();
        let err = app
            .create_template(CreateTemplateInput {
                name: "".into(),
                description: None,
                group_name: None,
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn list_templates() {
        let app = app();
        app.create_template(CreateTemplateInput {
            name: "Tpl1".into(),
            description: None,
            group_name: None,
        })
        .unwrap();
        app.create_template(CreateTemplateInput {
            name: "Tpl2".into(),
            description: None,
            group_name: None,
        })
        .unwrap();
        let list = app.list_templates().unwrap();
        assert!(list.len() >= 2);
    }

    #[test]
    fn delete_template() {
        let app = app();
        let tpl = app
            .create_template(CreateTemplateInput {
                name: "ToDelete".into(),
                description: None,
                group_name: None,
            })
            .unwrap();
        app.delete_template(&tpl.id).unwrap();
        let err = app.get_template(&tpl.id).unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn delete_nonexistent_fails() {
        let app = app();
        let err = app.delete_template("no-such-id").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }
}

mod template_items {
    use super::*;

    fn make_template(app: &App) -> Template {
        app.create_template(CreateTemplateInput {
            name: "Test".into(),
            description: None,
            group_name: None,
        })
        .unwrap()
    }

    #[test]
    fn add_item_to_template() {
        let app = app();
        let tpl = make_template(&app);
        let item = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: None,
                title: "Root Item".into(),
                description: None,
                relative_due_offset_days: Some(0),
                priority: None,
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();
        assert_eq!(item.title, "Root Item");
        assert_eq!(item.relative_due_offset_days, Some(0));
    }

    #[test]
    fn add_child_item() {
        let app = app();
        let tpl = make_template(&app);
        let root = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: None,
                title: "Root".into(),
                description: None,
                relative_due_offset_days: Some(0),
                priority: None,
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();
        let child = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: Some(root.id.clone()),
                title: "Child".into(),
                description: None,
                relative_due_offset_days: Some(7),
                priority: Some("high".into()),
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();
        assert_eq!(child.parent_item_id.as_deref(), Some(root.id.as_str()));
        assert_eq!(child.priority, "high");
    }

    #[test]
    fn show_template_includes_items() {
        let app = app();
        let tpl = make_template(&app);
        app.add_template_item(AddTemplateItemInput {
            template_id: tpl.id.clone(),
            parent_item_id: None,
            title: "Item 1".into(),
            description: None,
            relative_due_offset_days: Some(0),
            priority: None,
            tags: None,
            notes: None,
            custom_fields: None,
        })
        .unwrap();
        app.add_template_item(AddTemplateItemInput {
            template_id: tpl.id.clone(),
            parent_item_id: None,
            title: "Item 2".into(),
            description: None,
            relative_due_offset_days: Some(14),
            priority: None,
            tags: None,
            notes: None,
            custom_fields: None,
        })
        .unwrap();

        let full = app.get_template(&tpl.id).unwrap();
        assert_eq!(full.items.unwrap().len(), 2);
    }

    #[test]
    fn invalid_priority_rejected() {
        let app = app();
        let tpl = make_template(&app);
        let err = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: None,
                title: "Bad".into(),
                description: None,
                relative_due_offset_days: None,
                priority: Some("invalid".into()),
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }
}

mod template_activation {
    use super::*;

    fn setup_health_template(app: &App) -> (Template, String, String, String, String) {
        let _group = create_group(app, "Health", "#00ff00");
        let tpl = app
            .create_template(CreateTemplateInput {
                name: "Annual Health Checkup".into(),
                description: None,
                group_name: Some("Health".into()),
            })
            .unwrap();

        let root = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: None,
                title: "Annual Checkup".into(),
                description: None,
                relative_due_offset_days: Some(0),
                priority: None,
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();

        let eye = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: Some(root.id.clone()),
                title: "Eye Exam".into(),
                description: None,
                relative_due_offset_days: Some(0),
                priority: None,
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();

        let dental = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: Some(root.id.clone()),
                title: "Dental".into(),
                description: None,
                relative_due_offset_days: Some(14),
                priority: None,
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();

        let blood = app
            .add_template_item(AddTemplateItemInput {
                template_id: tpl.id.clone(),
                parent_item_id: Some(root.id.clone()),
                title: "Blood Work".into(),
                description: None,
                relative_due_offset_days: Some(30),
                priority: Some("high".into()),
                tags: None,
                notes: None,
                custom_fields: None,
            })
            .unwrap();

        (tpl, root.id, eye.id, dental.id, blood.id)
    }

    #[test]
    fn activate_creates_correct_number_of_tasks() {
        let app = app();
        let (tpl, ..) = setup_health_template(&app);
        let tasks = app.activate_template(&tpl.id, "2026-05-01").unwrap();
        assert_eq!(tasks.len(), 4);
    }

    #[test]
    fn activate_due_dates_offset_correctly() {
        let app = app();
        let (tpl, ..) = setup_health_template(&app);
        let tasks = app.activate_template(&tpl.id, "2026-05-01").unwrap();

        let checkup = tasks.iter().find(|t| t.title == "Annual Checkup").unwrap();
        assert_eq!(checkup.due_at.as_deref(), Some("2026-05-01T00:00:00Z"));

        let dental = tasks.iter().find(|t| t.title == "Dental").unwrap();
        assert_eq!(dental.due_at.as_deref(), Some("2026-05-15T00:00:00Z"));

        let blood = tasks.iter().find(|t| t.title == "Blood Work").unwrap();
        assert_eq!(blood.due_at.as_deref(), Some("2026-05-31T00:00:00Z"));
    }

    #[test]
    fn activate_preserves_tree_structure() {
        let app = app();
        let (tpl, ..) = setup_health_template(&app);
        let tasks = app.activate_template(&tpl.id, "2026-05-01").unwrap();

        let root = tasks.iter().find(|t| t.title == "Annual Checkup").unwrap();
        let tree = app.get_task_tree(&root.id).unwrap();
        assert_eq!(tree.children.len(), 3);
    }

    #[test]
    fn activate_inherits_group() {
        let app = app();
        let (tpl, ..) = setup_health_template(&app);
        let tasks = app.activate_template(&tpl.id, "2026-05-01").unwrap();

        for task in &tasks {
            assert_eq!(task.group.as_ref().unwrap().name, "Health");
        }
    }

    #[test]
    fn activate_preserves_priority() {
        let app = app();
        let (tpl, ..) = setup_health_template(&app);
        let tasks = app.activate_template(&tpl.id, "2026-05-01").unwrap();

        let blood = tasks.iter().find(|t| t.title == "Blood Work").unwrap();
        assert_eq!(blood.priority, "high");
    }

    #[test]
    fn delete_template_does_not_affect_activated_tasks() {
        let app = app();
        let (tpl, ..) = setup_health_template(&app);
        let tasks = app.activate_template(&tpl.id, "2026-05-01").unwrap();
        let root_id = tasks.iter().find(|t| t.title == "Annual Checkup").unwrap().id.clone();

        app.delete_template(&tpl.id).unwrap();

        let task = app.get_task(&root_id).unwrap();
        assert_eq!(task.title, "Annual Checkup");
    }

    #[test]
    fn activate_empty_template_fails() {
        let app = app();
        let tpl = app
            .create_template(CreateTemplateInput {
                name: "Empty".into(),
                description: None,
                group_name: None,
            })
            .unwrap();
        let err = app.activate_template(&tpl.id, "2026-05-01").unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn resolve_template_prefix() {
        let app = app();
        let tpl = app
            .create_template(CreateTemplateInput {
                name: "Prefix Test".into(),
                description: None,
                group_name: None,
            })
            .unwrap();
        let prefix = &tpl.id[..6];
        let resolved = app.resolve_template_id(prefix).unwrap();
        assert_eq!(resolved, tpl.id);
    }
}
