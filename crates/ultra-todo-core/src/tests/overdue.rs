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
