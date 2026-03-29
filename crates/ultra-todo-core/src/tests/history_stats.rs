use super::*;

fn create_task_in_group(app: &App, title: &str, due: &str, group_name: &str) -> Task {
    let group = app
        .list_groups()
        .unwrap()
        .into_iter()
        .find(|g| g.name == group_name)
        .unwrap_or_else(|| {
            app.create_group(CreateGroupInput {
                name: group_name.into(),
                color: "#ff0000".into(),
                icon: None,
            })
            .unwrap()
        });

    app.create_task(CreateTaskInput {
        title: title.into(),
        due_at: Some(due.into()),
        group_name: Some(group.name),
        ..Default::default()
    })
    .unwrap()
}

mod history_filtering {
    use super::*;

    #[test]
    fn history_lists_all_events() {
        let app = app();
        let t1 = create_task_with_due(&app, "Task X", "2026-04-01");
        app.complete_task(&t1.id).unwrap();
        let t2 = create_task_with_due(&app, "Task Y", "2026-04-05");
        app.postpone_task(&t2.id, "2026-04-10", Some("busy")).unwrap();
        app.skip_task(&t2.id).unwrap();

        let all = app.list_history(HistoryFilter::default()).unwrap();
        assert!(all.len() >= 5); // created x2, completed, postponed, skipped
    }

    #[test]
    fn filter_by_action() {
        let app = app();
        let t = create_task_with_due(&app, "Act", "2026-04-01");
        app.complete_task(&t.id).unwrap();

        let completed = app
            .list_history(HistoryFilter {
                action: Some("completed".into()),
                ..Default::default()
            })
            .unwrap();
        assert!(completed.len() >= 1);
        assert!(completed.iter().all(|e| e.action == "completed"));
    }

    #[test]
    fn filter_by_task() {
        let app = app();
        let t1 = create_task_with_due(&app, "Task A", "2026-04-01");
        app.complete_task(&t1.id).unwrap();
        let t2 = create_task_with_due(&app, "Task B", "2026-04-05");
        app.skip_task(&t2.id).unwrap();

        let t2_hist = app
            .list_history(HistoryFilter {
                task_id: Some(t2.id.clone()),
                ..Default::default()
            })
            .unwrap();
        assert!(t2_hist.len() >= 2); // created + skipped
        assert!(t2_hist.iter().all(|e| e.task_id == t2.id));
    }

    #[test]
    fn filter_by_group() {
        let app = app();
        let _t1 = create_task_in_group(&app, "Health task", "2026-04-01", "Health");
        let _t2 = create_task_in_group(&app, "Work task", "2026-04-01", "Work");

        let health = app
            .list_history(HistoryFilter {
                group: Some("Health".into()),
                ..Default::default()
            })
            .unwrap();
        assert!(health.len() >= 1);
    }

    #[test]
    fn filter_by_date_range() {
        let app = app();
        let _t = create_task_with_due(&app, "Dated", "2026-04-01");

        let ranged = app
            .list_history(HistoryFilter {
                from: Some("2026-01-01T00:00:00Z".into()),
                to: Some("2026-12-31T23:59:59Z".into()),
                ..Default::default()
            })
            .unwrap();
        assert!(ranged.len() >= 1);
    }

    #[test]
    fn filter_excludes_out_of_range() {
        let app = app();
        let _t = create_task_with_due(&app, "Dated2", "2026-04-01");

        let ranged = app
            .list_history(HistoryFilter {
                from: Some("2099-01-01T00:00:00Z".into()),
                to: Some("2099-12-31T23:59:59Z".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(ranged.len(), 0);
    }
}

mod statistics {
    use super::*;

    #[test]
    fn stats_count_actions() {
        let app = app();
        let t1 = create_task_with_due(&app, "S1", "2026-04-01");
        app.complete_task(&t1.id).unwrap();
        let t2 = create_task_with_due(&app, "S2", "2026-04-05");
        app.skip_task(&t2.id).unwrap();
        let t3 = create_task_with_due(&app, "S3", "2026-04-10");
        app.postpone_task(&t3.id, "2026-04-15", None).unwrap();

        let stats = app.get_stats(None).unwrap();
        assert!(stats.total_completed >= 1);
        assert!(stats.total_skipped >= 1);
        assert!(stats.total_postponed >= 1);
    }

    #[test]
    fn stats_avg_postpone_duration() {
        let app = app();
        let t = create_task_with_due(&app, "PP", "2026-04-01");
        app.postpone_task(&t.id, "2026-04-10", None).unwrap();

        let stats = app.get_stats(None).unwrap();
        assert!(stats.avg_postpone_duration_minutes > 0.0);
    }

    #[test]
    fn stats_filter_by_group() {
        let app = app();
        let t = create_task_in_group(&app, "GS", "2026-04-01", "Fitness");
        app.complete_task(&t.id).unwrap();

        let stats = app.get_stats(Some("Fitness")).unwrap();
        assert!(stats.total_completed >= 1);

        let stats_other = app.get_stats(Some("Nonexistent")).unwrap();
        assert_eq!(stats_other.total_completed, 0);
    }
}

mod task_show_history {
    use super::*;

    #[test]
    fn show_includes_history() {
        let app = app();
        let t = create_task_with_due(&app, "ShowH", "2026-04-05");
        app.postpone_task(&t.id, "2026-04-10", Some("busy")).unwrap();
        app.skip_task(&t.id).unwrap();

        let detail = app.get_task_with_history(&t.id).unwrap();
        let history = detail.history.expect("history should be Some");
        assert!(history.len() >= 3); // created + postponed + skipped
    }

    #[test]
    fn show_without_history_is_none() {
        let app = app();
        let t = create_task(&app, "NoHist");
        let detail = app.get_task(&t.id).unwrap();
        assert!(detail.history.is_none());
    }
}
