use super::StatusResponse;

#[test]
fn names_the_trainer_its_version_and_whether_someone_types() {
    let answer = serde_json::to_string(&StatusResponse::new("1.2.3", true)).unwrap();

    assert_eq!(
        answer,
        r#"{"name":"typetrainer","version":"1.2.3","typing":true}"#
    );
}
