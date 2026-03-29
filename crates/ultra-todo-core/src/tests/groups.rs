use super::*;

#[test]
fn create_returns_fields() {
    let app = app();
    let g = create_group(&app, "Health", "#4A90D9");
    assert_eq!(g.name, "Health");
    assert_eq!(g.color, "#4A90D9");
    assert!(!g.id.is_empty());
}

#[test]
fn list_includes_ungrouped_and_custom() {
    let app = app();
    create_group(&app, "Health", "#4A90D9");
    create_group(&app, "Household", "#7ED321");
    let groups = app.list_groups().unwrap();
    assert!(groups.len() >= 3);
    assert!(groups.iter().any(|g| g.name == "Ungrouped"));
    assert!(groups.iter().any(|g| g.name == "Health"));
    assert!(groups.iter().any(|g| g.name == "Household"));
}

#[test]
fn update_group_color() {
    let app = app();
    let g = create_group(&app, "Health", "#4A90D9");
    let updated = app
        .update_group(
            &g.id,
            UpdateGroupInput {
                color: Some("#FF5733".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(updated.color, "#FF5733");
    assert_eq!(updated.name, "Health");
}

#[test]
fn update_group_name() {
    let app = app();
    let g = create_group(&app, "Old", "#000");
    let updated = app
        .update_group(
            &g.id,
            UpdateGroupInput {
                name: Some("New".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(updated.name, "New");
}

#[test]
fn delete_group_moves_tasks_to_ungrouped() {
    let app = app();
    let g = create_group(&app, "Temp", "#000");
    let t = app
        .create_task(CreateTaskInput {
            title: "Orphan".into(),
            group_name: Some("Temp".into()),
            ..Default::default()
        })
        .unwrap();

    app.delete_group(&g.id).unwrap();

    let updated = app.get_task(&t.id).unwrap();
    assert_eq!(updated.group.as_ref().unwrap().name, "Ungrouped");
}

#[test]
fn cannot_delete_ungrouped() {
    let app = app();
    let groups = app.list_groups().unwrap();
    let ungrouped = groups.iter().find(|g| g.name == "Ungrouped").unwrap();
    let err = app.delete_group(&ungrouped.id).unwrap_err();
    assert!(matches!(err, AppError::Validation(_)));
}

#[test]
fn duplicate_name_rejected() {
    let app = app();
    create_group(&app, "Health", "#000");
    let err = app
        .create_group(CreateGroupInput {
            name: "Health".into(),
            color: "#FFF".into(),
            icon: None,
        })
        .unwrap_err();
    assert!(matches!(err, AppError::Database(_)));
}

#[test]
fn task_group_shows_in_task_json() {
    let app = app();
    create_group(&app, "Health", "#4A90D9");
    let t = app
        .create_task(CreateTaskInput {
            title: "Check".into(),
            group_name: Some("Health".into()),
            ..Default::default()
        })
        .unwrap();

    let json = serde_json::to_value(&t).unwrap();
    assert_eq!(json["group"]["name"], "Health");
    assert_eq!(json["group"]["color"], "#4A90D9");
}
