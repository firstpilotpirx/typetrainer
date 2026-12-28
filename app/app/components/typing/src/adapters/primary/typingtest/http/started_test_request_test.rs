use super::StartedTestRequest;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;

const TIME: &str = "2026-01-31T09:30:00+01:00";

fn start(
    seconds: u16,
    words: &[&str],
    started_at: &str,
) -> Result<TestStartValueObject, &'static str> {
    TestStartValueObject::try_from(StartedTestRequest {
        seconds,
        words: words.iter().map(|&word| word.to_owned()).collect(),
        started_at: started_at.to_owned(),
    })
}

#[test]
fn every_field_reaches_the_start() {
    let start = start(120, &["their", "way"], TIME).unwrap();

    assert_eq!(start.length, TestLengthEnum::Long);
    assert_eq!(start.words.words(), ["their", "way"]);
    assert_eq!(start.started_at.as_str(), TIME);
}

#[test]
fn a_wrong_field_is_named() {
    let refused = |result: Result<TestStartValueObject, &'static str>, field| {
        result.unwrap_err().contains(field)
    };

    assert!(refused(start(61, &["their"], TIME), "seconds"));
    assert!(refused(start(60, &[], TIME), "words"));
    assert!(refused(start(60, &["their"], "today"), "started_at"));
}
