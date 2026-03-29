use super::*;

mod tree_structure {
    use super::*;

    fn create_child(app: &App, title: &str, parent_id: &str) -> Task {
        app.create_task(CreateTaskInput {
            title: title.into(),
            parent_id: Some(parent_id.into()),
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn create_subtask_with_parent() {
        let app = app();
        let parent = create_task(&app, "Parent");
        let child = create_child(&app, "Child", &parent.id);
        assert_eq!(child.parent_id.as_deref(), Some(parent.id.as_str()));
    }

    #[test]
    fn tree_shows_children() {
        let app = app();
        let parent = create_task(&app, "Parent");
        create_child(&app, "C1", &parent.id);
        create_child(&app, "C2", &parent.id);
        create_child(&app, "C3", &parent.id);

        let tree = app.get_task_tree(&parent.id).unwrap();
        assert_eq!(tree.task.id, parent.id);
        assert_eq!(tree.children.len(), 3);
    }

    #[test]
    fn nested_subtask_tree() {
        let app = app();
        let parent = create_task(&app, "Parent");
        let c1 = create_child(&app, "C1", &parent.id);
        let _gc = create_child(&app, "GC1", &c1.id);

        let tree = app.get_task_tree(&parent.id).unwrap();
        assert_eq!(tree.children.len(), 1);
        assert_eq!(tree.children[0].children.len(), 1);
        assert_eq!(tree.children[0].children[0].task.title, "GC1");
    }

    #[test]
    fn list_tree_returns_only_roots() {
        let app = app();
        let parent = create_task(&app, "Parent");
        let _child = create_child(&app, "Child", &parent.id);
        let standalone = create_task(&app, "Standalone");

        let trees = app
            .list_tasks_tree(TaskFilter::default())
            .unwrap();
        let ids: Vec<&str> = trees.iter().map(|t| t.task.id.as_str()).collect();
        assert!(ids.contains(&parent.id.as_str()));
        assert!(ids.contains(&standalone.id.as_str()));
        assert!(!ids.iter().any(|id| *id == _child.id));
    }

    #[test]
    fn list_tree_nests_children() {
        let app = app();
        let parent = create_task(&app, "Parent");
        create_child(&app, "C1", &parent.id);
        create_child(&app, "C2", &parent.id);

        let trees = app
            .list_tasks_tree(TaskFilter::default())
            .unwrap();
        let parent_tree = trees.iter().find(|t| t.task.id == parent.id).unwrap();
        assert_eq!(parent_tree.children.len(), 2);
    }
}

mod group_inheritance {
    use super::*;

    #[test]
    fn child_inherits_parent_group() {
        let app = app();
        let g = create_group(&app, "Health", "#00FF00");
        let parent = app
            .create_task(CreateTaskInput {
                title: "Parent".into(),
                group_name: Some("Health".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(parent.group.as_ref().unwrap().name, "Health");

        let child = app
            .create_task(CreateTaskInput {
                title: "Child".into(),
                parent_id: Some(parent.id.clone()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(child.group.as_ref().unwrap().id, g.id);
    }

    #[test]
    fn child_can_override_group() {
        let app = app();
        create_group(&app, "Health", "#00FF00");
        let work = create_group(&app, "Work", "#0000FF");
        let parent = app
            .create_task(CreateTaskInput {
                title: "Parent".into(),
                group_name: Some("Health".into()),
                ..Default::default()
            })
            .unwrap();

        let child = app
            .create_task(CreateTaskInput {
                title: "Child".into(),
                parent_id: Some(parent.id.clone()),
                group_name: Some("Work".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(child.group.as_ref().unwrap().id, work.id);
    }

    #[test]
    fn child_without_parent_gets_ungrouped() {
        let app = app();
        let child = create_task(&app, "Solo");
        assert_eq!(child.group.as_ref().unwrap().name, "Ungrouped");
    }
}

mod cascading_delete {
    use super::*;

    fn create_child(app: &App, title: &str, parent_id: &str) -> Task {
        app.create_task(CreateTaskInput {
            title: title.into(),
            parent_id: Some(parent_id.into()),
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn delete_parent_cascades_to_children() {
        let app = app();
        let parent = create_task(&app, "Parent");
        let c1 = create_child(&app, "C1", &parent.id);
        let c2 = create_child(&app, "C2", &parent.id);

        app.delete_task(&parent.id, true).unwrap();
        assert!(matches!(
            app.get_task(&c1.id).unwrap_err(),
            AppError::NotFound(_)
        ));
        assert!(matches!(
            app.get_task(&c2.id).unwrap_err(),
            AppError::NotFound(_)
        ));
    }

    #[test]
    fn delete_parent_cascades_to_grandchildren() {
        let app = app();
        let parent = create_task(&app, "Parent");
        let c1 = create_child(&app, "C1", &parent.id);
        let gc = create_child(&app, "GC1", &c1.id);

        app.delete_task(&parent.id, true).unwrap();
        assert!(matches!(
            app.get_task(&gc.id).unwrap_err(),
            AppError::NotFound(_)
        ));
    }

    #[test]
    fn delete_parent_without_force_fails_when_has_children() {
        let app = app();
        let parent = create_task(&app, "Parent");
        create_child(&app, "C1", &parent.id);

        let err = app.delete_task(&parent.id, false).unwrap_err();
        assert!(matches!(err, AppError::DeleteRequiresConfirm(_)));
        assert_eq!(err.error_code(), "DELETE_REQUIRES_CONFIRM");
    }

    #[test]
    fn delete_leaf_without_force_succeeds() {
        let app = app();
        let leaf = create_task(&app, "Leaf");
        app.delete_task(&leaf.id, false).unwrap();
        assert!(matches!(
            app.get_task(&leaf.id).unwrap_err(),
            AppError::NotFound(_)
        ));
    }
}

mod prefix_matching {
    use super::*;

    #[test]
    fn full_id_resolves() {
        let app = app();
        let t = create_task(&app, "Test");
        let resolved = app.resolve_task_id(&t.id).unwrap();
        assert_eq!(resolved, t.id);
    }

    #[test]
    fn prefix_resolves_unique() {
        let app = app();
        let t = create_task(&app, "Test");
        let prefix = &t.id[..8];
        let resolved = app.resolve_task_id(prefix).unwrap();
        assert_eq!(resolved, t.id);
    }

    #[test]
    fn nonexistent_prefix_returns_not_found() {
        let app = app();
        let err = app.resolve_task_id("zzzzz-nonexistent").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
        assert_eq!(err.error_code(), "NOT_FOUND");
    }

    #[test]
    fn group_prefix_resolves() {
        let app = app();
        let g = create_group(&app, "MyGroup", "#FF0000");
        let prefix = &g.id[..8];
        let resolved = app.resolve_group_id(prefix).unwrap();
        assert_eq!(resolved, g.id);
    }

    #[test]
    fn group_nonexistent_prefix_returns_not_found() {
        let app = app();
        let err = app.resolve_group_id("zzzzz-nonexistent").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn ambiguous_id_error_code() {
        let err = AppError::AmbiguousId("test".into());
        assert_eq!(err.error_code(), "AMBIGUOUS_ID");
    }
}
