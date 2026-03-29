use super::*;

#[test]
fn task_roundtrips_through_json() {
    let app = app();
    let t = create_task_with_due(&app, "Serialize me", "2026-05-01");
    let json_str = serde_json::to_string(&t).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();

    assert_eq!(parsed["title"], "Serialize me");
    assert_eq!(parsed["status"], "pending");
    assert_eq!(parsed["due_at"], "2026-05-01T00:00:00Z");
    assert_eq!(parsed["is_overdue"], false);
    assert!(parsed["group"].is_object());
    assert_eq!(parsed["group"]["name"], "Ungrouped");
}

#[test]
fn delete_result_serializes() {
    let app = app();
    let t = create_task(&app, "Del");
    let result = app.delete_task(&t.id, true).unwrap();
    let json_str = serde_json::to_string(&result).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(parsed["deleted"], true);
    assert_eq!(parsed["title"], "Del");
}

#[test]
fn group_serializes() {
    let app = app();
    let g = create_group(&app, "Test", "#ABC");
    let json_str = serde_json::to_string(&g).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert_eq!(parsed["name"], "Test");
    assert_eq!(parsed["color"], "#ABC");
}
