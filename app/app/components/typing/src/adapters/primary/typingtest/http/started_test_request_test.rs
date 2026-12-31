use serde_json::{Value, json};

use super::StartedTestRequest;
use crate::PracticeKindEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::lib_test::{length, practice as practice_of, start_by_steps};

const TIME: &str = "2026-01-31T09:30:00+01:00";

fn start(seconds: u16, words: &[&str], started_at: &str) -> Result<TestStartValueObject, String> {
    TestStartValueObject::try_from(StartedTestRequest {
        seconds,
        words: words.iter().map(|&word| word.to_owned()).collect(),
        started_at: started_at.to_owned(),
        practice: None,
        steps: None,
    })
}

#[test]
fn every_field_reaches_the_start() {
    let start = start(90, &["their", "way"], TIME).unwrap();

    assert_eq!(start.length, length(90));
    assert_eq!(start.words.words(), ["their", "way"]);
    assert_eq!(start.started_at.as_str(), TIME);
    assert_eq!(start.practice, None);
}

#[test]
fn a_wrong_field_is_named() {
    let refused =
        |result: Result<TestStartValueObject, String>, field| result.unwrap_err().contains(field);

    assert!(refused(start(301, &["their"], TIME), "from 10 to 300"));
    assert!(refused(start(60, &[], TIME), "words"));
    assert!(refused(start(60, &["their"], "today"), "started_at"));
}

#[test]
fn the_practice_reaches_the_start() {
    let read = |capitals: bool| {
        let body = json!({
            "seconds": 60, "words": ["12"], "started_at": TIME,
            "practice": { "what": "numbers", "group": "gone", "chosen": [], "capitals": capitals },
        });
        let request: StartedTestRequest = serde_json::from_value(body).unwrap();
        TestStartValueObject::try_from(request)
    };

    let practice = read(false).unwrap().practice;
    assert_eq!(
        practice,
        Some(practice_of(PracticeKindEnum::Numbers, "gone", &[]))
    );
    assert!(read(true).unwrap_err().contains("capital"));
}

#[test]
fn the_steps_reach_the_start_only_without_a_practice() {
    let read = |practice: Value| {
        let line = json!({ "what": "letters", "name": "b", "step": "keys", "words": ["bnbn"] });
        let body = json!({
            "seconds": 60, "words": ["bnbn"], "started_at": TIME, "practice": practice,
            "steps": { "spots": [{ "what": "letters", "name": "b" }], "lines": [line] },
        });
        let request: StartedTestRequest = serde_json::from_value(body).unwrap();
        TestStartValueObject::try_from(request)
    };
    let choice = json!({ "what": "words", "group": "all", "chosen": [], "capitals": false });

    assert_eq!(
        read(Value::Null).unwrap().steps,
        start_by_steps(&["bnbn"]).steps
    );
    assert!(read(choice).unwrap_err().contains("either"));
}
