use super::*;

#[test]
fn not_found_code() {
    let app = app();
    let err = app.get_task("x").unwrap_err();
    assert_eq!(err.error_code(), "NOT_FOUND");
}

#[test]
fn validation_code() {
    let app = app();
    let err = app
        .create_task(CreateTaskInput {
            title: "".into(),
            ..Default::default()
        })
        .unwrap_err();
    assert_eq!(err.error_code(), "VALIDATION");
}
