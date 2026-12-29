use super::StartTimedTestRequest;

#[test]
fn the_length_is_read() {
    let request: StartTimedTestRequest = serde_json::from_str(r#"{"seconds":120}"#).unwrap();

    assert_eq!(request.seconds, 120);
}

#[test]
fn an_unknown_field_is_refused() {
    assert!(serde_json::from_str::<StartTimedTestRequest>(r#"{"seconds":60,"mode":"x"}"#).is_err());
}
