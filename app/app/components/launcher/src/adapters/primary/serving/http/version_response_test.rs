use super::VersionResponse;

#[test]
fn says_the_version_and_nothing_else_to_the_pages_of_every_version() {
    let answer = serde_json::to_string(&VersionResponse::new("1.2.3")).unwrap();

    assert_eq!(answer, r#"{"version":"1.2.3"}"#);
}
