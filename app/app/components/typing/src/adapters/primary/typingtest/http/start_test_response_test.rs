use super::StartTestResponse;
use crate::adapters::primary::typingtest::http::start_timed_test_response::StartTimedTestResponse;

#[test]
fn the_answer_is_that_of_the_newer_call() {
    let newer = StartTimedTestResponse {
        id: "a".to_owned(),
        seconds: 120,
        words: vec!["their".to_owned()],
        trained: None,
    };
    let expected = serde_json::to_value(&newer).unwrap();

    let answer = serde_json::to_value(StartTestResponse::from(newer)).unwrap();

    assert_eq!(answer, expected);
}
