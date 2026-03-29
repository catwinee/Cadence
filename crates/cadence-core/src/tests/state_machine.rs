use super::*;

mod complete {
    use super::*;

    #[test]
    fn completes_pending_task() {
        let app = app();
        let t = create_task_with_due(&app, "Task A", "2026-04-10");
        let completed = app.complete_task(&t.id).unwrap();
        assert_eq!(completed.status, "completed");
        assert!(completed.completed_at.is_some());
    }

    #[test]
    fn cannot_complete_completed_task() {
        let app = app();
        let t = create_task_with_due(&app, "Task A", "2026-04-10");
        app.complete_task(&t.id).unwrap();
        let err = app.complete_task(&t.id).unwrap_err();
        assert!(matches!(err, AppError::InvalidState(_)));
        assert_eq!(err.error_code(), "ALREADY_COMPLETED");
    }

    #[test]
    fn cannot_complete_skipped_task() {
        let app = app();
        let t = create_task_with_due(&app, "Task B", "2026-04-10");
        app.skip_task(&t.id).unwrap();
        let err = app.complete_task(&t.id).unwrap_err();
        assert!(matches!(err, AppError::InvalidState(_)));
    }

    #[test]
    fn cannot_complete_cancelled_task() {
        let app = app();
        let t = create_task(&app, "Task C");
        app.cancel_task(&t.id).unwrap();
        let err = app.complete_task(&t.id).unwrap_err();
        assert!(matches!(err, AppError::InvalidState(_)));
    }

    #[test]
    fn logs_history_entry() {
        let app = app();
        let t = create_task_with_due(&app, "Task H", "2026-04-10");
        app.complete_task(&t.id).unwrap();
        let history = app.get_task_history(&t.id).unwrap();
        assert!(history.iter().any(|h| h.action == "completed"));
    }
}

mod skip {
    use super::*;

    #[test]
    fn skips_pending_task() {
        let app = app();
        let t = create_task_with_due(&app, "Task B", "2026-04-10");
        let skipped = app.skip_task(&t.id).unwrap();
        assert_eq!(skipped.status, "skipped");
        assert!(skipped.completed_at.is_some());
    }

    #[test]
    fn cannot_skip_completed_task() {
        let app = app();
        let t = create_task(&app, "Task");
        app.complete_task(&t.id).unwrap();
        let err = app.skip_task(&t.id).unwrap_err();
        assert!(matches!(err, AppError::InvalidState(_)));
    }

    #[test]
    fn logs_history_entry() {
        let app = app();
        let t = create_task(&app, "Task S");
        app.skip_task(&t.id).unwrap();
        let history = app.get_task_history(&t.id).unwrap();
        assert!(history.iter().any(|h| h.action == "skipped"));
    }
}

mod cancel {
    use super::*;

    #[test]
    fn cancels_pending_task() {
        let app = app();
        let t = create_task(&app, "Task C");
        let cancelled = app.cancel_task(&t.id).unwrap();
        assert_eq!(cancelled.status, "cancelled");
    }

    #[test]
    fn cancelled_has_no_completed_at() {
        let app = app();
        let t = create_task(&app, "Task C2");
        let cancelled = app.cancel_task(&t.id).unwrap();
        assert!(cancelled.completed_at.is_none());
    }

    #[test]
    fn cannot_cancel_completed_task() {
        let app = app();
        let t = create_task(&app, "Task");
        app.complete_task(&t.id).unwrap();
        let err = app.cancel_task(&t.id).unwrap_err();
        assert!(matches!(err, AppError::InvalidState(_)));
    }

    #[test]
    fn logs_history_entry() {
        let app = app();
        let t = create_task(&app, "Task X");
        app.cancel_task(&t.id).unwrap();
        let history = app.get_task_history(&t.id).unwrap();
        assert!(history.iter().any(|h| h.action == "cancelled"));
    }
}

mod postpone {
    use super::*;

    #[test]
    fn postpone_updates_due_date() {
        let app = app();
        let t = create_task_with_due(&app, "Task D", "2026-04-10");
        let postponed = app
            .postpone_task(&t.id, "2026-04-15", Some("Too busy"))
            .unwrap();
        assert_eq!(postponed.due_at.as_deref(), Some("2026-04-15T00:00:00Z"));
    }

    #[test]
    fn postpone_increments_count() {
        let app = app();
        let t = create_task_with_due(&app, "Task D", "2026-04-10");
        let p1 = app.postpone_task(&t.id, "2026-04-15", None).unwrap();
        assert_eq!(p1.postpone_count, 1);

        let p2 = app.postpone_task(&t.id, "2026-04-20", None).unwrap();
        assert_eq!(p2.postpone_count, 2);
    }

    #[test]
    fn postpone_tracks_total_minutes() {
        let app = app();
        let t = create_task_with_due(&app, "Task D", "2026-04-10");
        let postponed = app.postpone_task(&t.id, "2026-04-15", None).unwrap();
        assert!(postponed.total_postpone_minutes > 0);
    }

    #[test]
    fn postpone_requires_due_date() {
        let app = app();
        let t = create_task(&app, "No due");
        let err = app.postpone_task(&t.id, "2026-04-15", None).unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn cannot_postpone_completed_task() {
        let app = app();
        let t = create_task_with_due(&app, "Done", "2026-04-10");
        app.complete_task(&t.id).unwrap();
        let err = app.postpone_task(&t.id, "2026-04-20", None).unwrap_err();
        assert!(matches!(err, AppError::InvalidState(_)));
    }

    #[test]
    fn postpone_keeps_status_pending() {
        let app = app();
        let t = create_task_with_due(&app, "Task P", "2026-04-10");
        let postponed = app.postpone_task(&t.id, "2026-04-20", None).unwrap();
        assert_eq!(postponed.status, "pending");
    }

    #[test]
    fn postpone_with_reason() {
        let app = app();
        let t = create_task_with_due(&app, "Task R", "2026-04-10");
        app.postpone_task(&t.id, "2026-04-15", Some("vacation"))
            .unwrap();
        let history = app.get_task_history(&t.id).unwrap();
        let postpone_entry = history.iter().find(|h| h.action == "postponed").unwrap();
        let details = postpone_entry.details.as_ref().unwrap();
        assert_eq!(details["reason"], "vacation");
    }

    #[test]
    fn postpone_logs_history() {
        let app = app();
        let t = create_task_with_due(&app, "Task H", "2026-04-10");
        app.postpone_task(&t.id, "2026-04-15", None).unwrap();
        app.postpone_task(&t.id, "2026-04-20", None).unwrap();
        let history = app.get_task_history(&t.id).unwrap();
        let postpone_entries: Vec<_> = history.iter().filter(|h| h.action == "postponed").collect();
        assert_eq!(postpone_entries.len(), 2);
    }
}

mod undo {
    use super::*;

    #[test]
    fn undo_complete_restores_pending() {
        let app = app();
        let t = create_task_with_due(&app, "Task A", "2026-04-10");
        app.complete_task(&t.id).unwrap();

        let result = app.undo().unwrap();
        assert_eq!(result.action, "undo_complete");
        assert_eq!(result.task.status, "pending");
        assert!(result.task.completed_at.is_none());
    }

    #[test]
    fn undo_skip_restores_pending() {
        let app = app();
        let t = create_task(&app, "Task B");
        app.skip_task(&t.id).unwrap();

        let result = app.undo().unwrap();
        assert_eq!(result.action, "undo_skip");
        assert_eq!(result.task.status, "pending");
    }

    #[test]
    fn undo_cancel_restores_pending() {
        let app = app();
        let t = create_task(&app, "Task C");
        app.cancel_task(&t.id).unwrap();

        let result = app.undo().unwrap();
        assert_eq!(result.action, "undo_cancel");
        assert_eq!(result.task.status, "pending");
    }

    #[test]
    fn undo_postpone_restores_due_date() {
        let app = app();
        let t = create_task_with_due(&app, "Task D", "2026-04-10");
        app.postpone_task(&t.id, "2026-04-15", None).unwrap();

        let result = app.undo().unwrap();
        assert_eq!(result.action, "undo_postpone");
        assert_eq!(
            result.task.due_at.as_deref(),
            Some("2026-04-10T00:00:00Z")
        );
        assert_eq!(result.task.postpone_count, 0);
        assert_eq!(result.task.total_postpone_minutes, 0);
    }

    #[test]
    fn undo_removes_history_entry() {
        let app = app();
        let t = create_task(&app, "Task E");
        app.complete_task(&t.id).unwrap();
        let history_before = app.get_task_history(&t.id).unwrap();
        assert!(history_before.iter().any(|h| h.action == "completed"));

        app.undo().unwrap();
        let history_after = app.get_task_history(&t.id).unwrap();
        assert!(!history_after.iter().any(|h| h.action == "completed"));
    }

    #[test]
    fn nothing_to_undo() {
        let app = app();
        let err = app.undo().unwrap_err();
        assert!(matches!(err, AppError::NothingToUndo));
        assert_eq!(err.error_code(), "NOTHING_TO_UNDO");
    }

    #[test]
    fn undo_only_works_once() {
        let app = app();
        let t = create_task(&app, "Task F");
        app.complete_task(&t.id).unwrap();
        app.undo().unwrap();
        let err = app.undo().unwrap_err();
        assert!(matches!(err, AppError::NothingToUndo));
    }

    #[test]
    fn undo_only_last_operation() {
        let app = app();
        let t1 = create_task(&app, "First");
        let t2 = create_task(&app, "Second");
        app.complete_task(&t1.id).unwrap();
        app.complete_task(&t2.id).unwrap();

        let result = app.undo().unwrap();
        assert_eq!(result.task.id, t2.id);

        let t1_check = app.get_task(&t1.id).unwrap();
        assert_eq!(t1_check.status, "completed");
    }
}

mod history {
    use super::*;

    #[test]
    fn complete_creates_entry() {
        let app = app();
        let t = create_task(&app, "Hist");
        app.complete_task(&t.id).unwrap();
        let entries = app.get_task_history(&t.id).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].action, "created");
        assert_eq!(entries[1].action, "completed");
        assert_eq!(entries[1].task_id, t.id);
    }

    #[test]
    fn multiple_actions_ordered() {
        let app = app();
        let t = create_task_with_due(&app, "Multi", "2026-04-10");
        app.postpone_task(&t.id, "2026-04-15", None).unwrap();
        app.postpone_task(&t.id, "2026-04-20", None).unwrap();
        app.complete_task(&t.id).unwrap();

        let entries = app.get_task_history(&t.id).unwrap();
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].action, "created");
        assert_eq!(entries[1].action, "postponed");
        assert_eq!(entries[2].action, "postponed");
        assert_eq!(entries[3].action, "completed");
    }

    #[test]
    fn nonexistent_task_returns_error() {
        let app = app();
        let err = app.get_task_history("no-such-id").unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn postpone_details_contain_dates() {
        let app = app();
        let t = create_task_with_due(&app, "Detail", "2026-04-10");
        app.postpone_task(&t.id, "2026-04-15", Some("busy"))
            .unwrap();

        let entries = app.get_task_history(&t.id).unwrap();
        assert_eq!(entries[0].action, "created");
        let entry = &entries[1];
        let details = entry.details.as_ref().unwrap();
        assert_eq!(details["from"], "2026-04-10T00:00:00Z");
        assert_eq!(details["to"], "2026-04-15T00:00:00Z");
        assert_eq!(details["reason"], "busy");
    }
}

mod overdue_with_state {
    use super::*;

    #[test]
    fn completed_task_is_not_overdue() {
        let app = app();
        let t = create_task_with_due(&app, "Old", "2020-01-01");
        assert!(t.is_overdue);

        let completed = app.complete_task(&t.id).unwrap();
        assert!(!completed.is_overdue);
    }

    #[test]
    fn cancelled_task_is_not_overdue() {
        let app = app();
        let t = create_task_with_due(&app, "Old", "2020-01-01");
        let cancelled = app.cancel_task(&t.id).unwrap();
        assert!(!cancelled.is_overdue);
    }
}
