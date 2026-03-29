use super::*;

mod pattern_parsing {
    use crate::models::recurrence::{parse_recurrence_pattern, RecurrencePattern};

    #[test]
    fn simple_weeks() {
        let p = parse_recurrence_pattern("2 weeks").unwrap();
        assert_eq!(p, RecurrencePattern::Simple { value: 2, unit: "week".into() });
    }

    #[test]
    fn simple_year_singular() {
        let p = parse_recurrence_pattern("1 year").unwrap();
        assert_eq!(p, RecurrencePattern::Simple { value: 1, unit: "year".into() });
    }

    #[test]
    fn simple_months() {
        let p = parse_recurrence_pattern("3 months").unwrap();
        assert_eq!(p, RecurrencePattern::Simple { value: 3, unit: "month".into() });
    }

    #[test]
    fn simple_days() {
        let p = parse_recurrence_pattern("14 days").unwrap();
        assert_eq!(p, RecurrencePattern::Simple { value: 14, unit: "day".into() });
    }

    #[test]
    fn invalid_pattern_rejected() {
        assert!(parse_recurrence_pattern("not valid").is_err());
    }

    #[test]
    fn invalid_unit_rejected() {
        assert!(parse_recurrence_pattern("2 centuries").is_err());
    }

    #[test]
    fn weekly_on_days() {
        let p = parse_recurrence_pattern("weekly mon,wed,fri").unwrap();
        assert_eq!(p, RecurrencePattern::WeeklyOnDays {
            days: vec!["mon".into(), "wed".into(), "fri".into()]
        });
    }

    #[test]
    fn monthly_on_day() {
        let p = parse_recurrence_pattern("monthly 15").unwrap();
        assert_eq!(p, RecurrencePattern::MonthlyOnDay { day: 15 });
    }

    #[test]
    fn monthly_nth_weekday() {
        let p = parse_recurrence_pattern("monthly first mon").unwrap();
        assert_eq!(p, RecurrencePattern::MonthlyOnNthWeekday {
            nth: "first".into(),
            weekday: "mon".into()
        });
    }

    #[test]
    fn yearly_lunar() {
        let p = parse_recurrence_pattern("yearly lunar 8-15").unwrap();
        assert_eq!(p, RecurrencePattern::YearlyLunar { month: 8, day: 15, leap_month: false });
    }
}

mod create_recurring_task {
    use super::*;

    #[test]
    fn create_with_recurrence_shows_rule() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Change sheets".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("2 weeks".into()),
            anchor_mode: Some("floating".into()),
            ..Default::default()
        }).unwrap();
        let r = task.recurrence.unwrap();
        assert_eq!(r.anchor_mode, "floating");
        assert_eq!(r.pattern, crate::models::recurrence::RecurrencePattern::Simple {
            value: 2, unit: "week".into()
        });
    }

    #[test]
    fn create_fixed_recurring() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Eye exam".into(),
            due_at: Some("2026-03-01".into()),
            recurrence_pattern: Some("1 year".into()),
            anchor_mode: Some("fixed".into()),
            ..Default::default()
        }).unwrap();
        let r = task.recurrence.unwrap();
        assert_eq!(r.anchor_mode, "fixed");
        assert_eq!(r.anchor_date, "2026-03-01T00:00:00Z");
    }

    #[test]
    fn default_anchor_is_fixed() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Test".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("1 month".into()),
            ..Default::default()
        }).unwrap();
        assert_eq!(task.recurrence.unwrap().anchor_mode, "fixed");
    }

    #[test]
    fn recurrence_without_due_date_rejected() {
        let app = app();
        let err = app.create_task(CreateTaskInput {
            title: "No due".into(),
            recurrence_pattern: Some("2 weeks".into()),
            ..Default::default()
        }).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn invalid_anchor_mode_rejected() {
        let app = app();
        let err = app.create_task(CreateTaskInput {
            title: "Bad anchor".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("2 weeks".into()),
            anchor_mode: Some("broken".into()),
            ..Default::default()
        }).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }
}

mod auto_generation {
    use super::*;

    #[test]
    fn complete_generates_next_instance() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Recurring task".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("2 weeks".into()),
            anchor_mode: Some("fixed".into()),
            ..Default::default()
        }).unwrap();

        app.complete_task(&task.id).unwrap();

        let tasks = app.list_tasks(TaskFilter { include_all: false, ..Default::default() }).unwrap();
        let next = tasks.iter().find(|t| t.title == "Recurring task" && t.status == "pending");
        assert!(next.is_some(), "Next instance should be generated");

        let next = next.unwrap();
        assert_eq!(next.due_at.as_deref(), Some("2026-04-15T00:00:00Z"));
        assert!(next.recurrence.is_some());
    }

    #[test]
    fn skip_generates_next_instance() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Eye exam".into(),
            due_at: Some("2026-03-01".into()),
            recurrence_pattern: Some("1 year".into()),
            anchor_mode: Some("fixed".into()),
            ..Default::default()
        }).unwrap();

        app.skip_task(&task.id).unwrap();

        let tasks = app.list_tasks(TaskFilter { include_all: false, ..Default::default() }).unwrap();
        let next = tasks.iter().find(|t| t.title == "Eye exam" && t.status == "pending");
        assert!(next.is_some());
        assert_eq!(next.unwrap().due_at.as_deref(), Some("2027-03-01T00:00:00Z"));
    }

    #[test]
    fn cancel_does_not_generate_next() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Cancel me".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("1 month".into()),
            ..Default::default()
        }).unwrap();

        app.cancel_task(&task.id).unwrap();

        let tasks = app.list_tasks(TaskFilter { include_all: false, ..Default::default() }).unwrap();
        assert!(tasks.iter().all(|t| t.title != "Cancel me"));
    }

    #[test]
    fn postpone_does_not_generate_next() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Quarterly review".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("3 months".into()),
            anchor_mode: Some("fixed".into()),
            ..Default::default()
        }).unwrap();

        let all_before = app.list_tasks(TaskFilter { include_all: true, ..Default::default() }).unwrap();
        let count_before = all_before.len();

        app.postpone_task(&task.id, "2026-04-15", None).unwrap();

        let all_after = app.list_tasks(TaskFilter { include_all: true, ..Default::default() }).unwrap();
        assert_eq!(all_after.len(), count_before);
    }
}

mod projection {
    use super::*;

    #[test]
    fn project_simple_fixed() {
        let app = app();
        app.create_task(CreateTaskInput {
            title: "Bi-weekly".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("2 weeks".into()),
            anchor_mode: Some("fixed".into()),
            ..Default::default()
        }).unwrap();

        let projections = app.project_recurrences("2026-04-01", "2026-06-30").unwrap();
        assert!(!projections.is_empty());
        assert!(projections.iter().all(|p| p.virtual_instance));
        assert!(projections.iter().all(|p| p.title == "Bi-weekly"));

        let dates: Vec<&str> = projections.iter().map(|p| p.due_at.as_str()).collect();
        assert!(dates.contains(&"2026-04-15T00:00:00Z"));
        assert!(dates.contains(&"2026-04-29T00:00:00Z"));
    }

    #[test]
    fn project_yearly() {
        let app = app();
        app.create_task(CreateTaskInput {
            title: "Annual".into(),
            due_at: Some("2026-03-01".into()),
            recurrence_pattern: Some("1 year".into()),
            anchor_mode: Some("fixed".into()),
            ..Default::default()
        }).unwrap();

        let projections = app.project_recurrences("2026-04-01", "2028-12-31").unwrap();
        let dates: Vec<&str> = projections.iter().map(|p| p.due_at.as_str()).collect();
        assert!(dates.contains(&"2027-03-01T00:00:00Z"));
        assert!(dates.contains(&"2028-03-01T00:00:00Z"));
    }
}

mod recurrence_in_show {
    use super::*;

    #[test]
    fn show_includes_recurrence_json() {
        let app = app();
        let task = app.create_task(CreateTaskInput {
            title: "Show test".into(),
            due_at: Some("2026-04-01".into()),
            recurrence_pattern: Some("2 weeks".into()),
            anchor_mode: Some("floating".into()),
            ..Default::default()
        }).unwrap();

        let json = serde_json::to_value(&task).unwrap();
        assert!(json["recurrence"].is_object());
        assert_eq!(json["recurrence"]["pattern"]["type"], "simple");
        assert_eq!(json["recurrence"]["pattern"]["value"], 2);
        assert_eq!(json["recurrence"]["pattern"]["unit"], "week");
        assert_eq!(json["recurrence"]["anchor_mode"], "floating");
    }

    #[test]
    fn non_recurring_has_no_recurrence() {
        let app = app();
        let task = create_task(&app, "Plain task");
        let json = serde_json::to_value(&task).unwrap();
        assert!(json.get("recurrence").is_none() || json["recurrence"].is_null());
    }
}
