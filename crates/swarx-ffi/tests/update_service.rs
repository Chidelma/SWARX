use swarx_ffi::{BridgeError, UpdateService};

#[test]
fn asks_the_swarx_releases_on_github() {
    assert_eq!(
        UpdateService::new().latest_release_url(),
        "https://api.github.com/repos/Chidelma/SWARX/releases/latest"
    );
}

#[test]
fn explains_an_answer_it_cannot_read() {
    let error = UpdateService::new()
        .offer("not json".to_owned(), "26.12.3.7".to_owned())
        .expect_err("an unreadable answer");
    assert!(matches!(error, BridgeError::Update { .. }));
}

#[test]
fn reports_a_missing_package_file() {
    let error = UpdateService::new()
        .package_matches(
            "/no/such/swarx.pkg".to_owned(),
            String::new(),
            "swarx.pkg".to_owned(),
        )
        .expect_err("a missing file");
    assert!(matches!(error, BridgeError::Update { .. }));
}
