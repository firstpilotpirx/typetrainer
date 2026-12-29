use super::StatusResponse;

#[test]
fn names_the_trainer_and_its_version() {
    let answer = serde_json::to_string(&StatusResponse::of_version("1.2.3")).unwrap();

    assert_eq!(answer, r#"{"name":"typetrainer","version":"1.2.3"}"#);
}
