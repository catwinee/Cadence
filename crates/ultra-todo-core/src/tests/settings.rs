use super::*;

#[test]
fn get_existing() {
    let app = app();
    let v = app.get_setting("day_start_hour").unwrap();
    assert_eq!(v, Some("0".to_string()));
}

#[test]
fn get_nonexistent_returns_none() {
    let app = app();
    let v = app.get_setting("does_not_exist").unwrap();
    assert!(v.is_none());
}

#[test]
fn set_overrides_value() {
    let app = app();
    app.set_setting("day_start_hour", "4").unwrap();
    assert_eq!(
        app.get_setting("day_start_hour").unwrap(),
        Some("4".to_string())
    );
}

#[test]
fn set_creates_new_key() {
    let app = app();
    app.set_setting("custom_key", "custom_value").unwrap();
    assert_eq!(
        app.get_setting("custom_key").unwrap(),
        Some("custom_value".to_string())
    );
}

#[test]
fn list_returns_all() {
    let app = app();
    app.set_setting("extra", "value").unwrap();
    let s = app.list_settings().unwrap();
    assert!(s.len() >= 3);
    assert_eq!(s.get("extra").unwrap(), "value");
}
