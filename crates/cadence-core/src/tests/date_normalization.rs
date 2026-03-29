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
