use super::*;

mod json_export {
    use super::*;

    #[test]
    fn export_contains_all_sections() {
        let app = app();
        create_task(&app, "Export Test");
        let export = app.export_json().unwrap();
        assert!(export["tasks"].as_array().unwrap().len() >= 1);
        assert!(export["groups"].as_array().unwrap().len() >= 1);
        assert!(export["history"].as_array().unwrap().len() >= 1);
        assert!(export["settings"].as_object().unwrap().len() >= 1);
    }

    #[test]
    fn export_includes_completed_tasks() {
        let app = app();
        let t = create_task(&app, "Done");
        app.complete_task(&t.id).unwrap();
        let export = app.export_json().unwrap();
        let tasks = export["tasks"].as_array().unwrap();
        let completed = tasks.iter().find(|t| t["title"] == "Done").unwrap();
        assert_eq!(completed["status"], "completed");
    }

    #[test]
    fn export_includes_groups() {
        let app = app();
        create_group(&app, "TestGroup", "#ff0000");
        let export = app.export_json().unwrap();
        let groups = export["groups"].as_array().unwrap();
        assert!(groups.iter().any(|g| g["name"] == "TestGroup"));
    }

    #[test]
    fn export_includes_history() {
        let app = app();
        let t = create_task(&app, "HistExport");
        app.complete_task(&t.id).unwrap();
        let export = app.export_json().unwrap();
        let history = export["history"].as_array().unwrap();
        assert!(history.len() >= 2); // created + completed
    }
}

mod ical_export {
    use super::*;

    #[test]
    fn ical_has_vcalendar() {
        let app = app();
        create_task(&app, "ICal Test");
        let ical = app.export_ical().unwrap();
        assert!(ical.contains("BEGIN:VCALENDAR"));
        assert!(ical.contains("END:VCALENDAR"));
        assert!(ical.contains("VERSION:2.0"));
    }

    #[test]
    fn ical_has_vtodo_entries() {
        let app = app();
        create_task_with_due(&app, "Due Task", "2026-05-01");
        let ical = app.export_ical().unwrap();
        assert!(ical.contains("BEGIN:VTODO"));
        assert!(ical.contains("END:VTODO"));
        assert!(ical.contains("SUMMARY:Due Task"));
    }

    #[test]
    fn ical_due_date_formatted() {
        let app = app();
        create_task_with_due(&app, "DueICal", "2026-05-01");
        let ical = app.export_ical().unwrap();
        assert!(ical.contains("DUE:20260501T000000Z"));
    }

    #[test]
    fn ical_priority_mapping() {
        let app = app();
        app.create_task(CreateTaskInput {
            title: "Urgent".into(),
            priority: Some("urgent".into()),
            ..Default::default()
        })
        .unwrap();
        let ical = app.export_ical().unwrap();
        assert!(ical.contains("PRIORITY:1"));
    }

    #[test]
    fn ical_completed_status() {
        let app = app();
        let t = create_task(&app, "CompICal");
        app.complete_task(&t.id).unwrap();
        let ical = app.export_ical().unwrap();
        assert!(ical.contains("STATUS:COMPLETED"));
    }
}

mod day_start_hour {
    use super::*;

    #[test]
    fn default_day_start_hour_is_zero() {
        let app = app();
        let val = app.get_setting("day_start_hour").unwrap();
        assert_eq!(val.as_deref(), Some("0"));
    }

    #[test]
    fn config_set_get_roundtrip() {
        let app = app();
        app.set_setting("day_start_hour", "4").unwrap();
        let val = app.get_setting("day_start_hour").unwrap();
        assert_eq!(val.as_deref(), Some("4"));
    }

    #[test]
    fn config_list_includes_setting() {
        let app = app();
        app.set_setting("day_start_hour", "4").unwrap();
        let settings = app.list_settings().unwrap();
        assert_eq!(settings.get("day_start_hour").unwrap(), "4");
    }
}
