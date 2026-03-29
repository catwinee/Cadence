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
