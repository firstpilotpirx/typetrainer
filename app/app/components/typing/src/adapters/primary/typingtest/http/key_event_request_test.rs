use serde_json::json;

use super::{KeyEventRequest, KeyEventValueObject, KeyKindEnum};

const SEQ: u32 = 3;
const AT_MS: u32 = 250;

fn key(expected: &str, typed: &str) -> Result<KeyEventValueObject, &'static str> {
    let body = json!({
        "seq": SEQ, "kind": "release", "at_ms": AT_MS, "expected": expected, "typed": typed,
        "word": 1, "position": 2, "correction": true,
    });
    let request: KeyEventRequest = serde_json::from_value(body).unwrap();
    KeyEventValueObject::try_from(request)
}

#[test]
fn every_field_reaches_the_key() {
    let key = key("t", "Shift").unwrap();

    assert_eq!((key.seq, key.at_ms, key.expected), (SEQ, AT_MS, 't'));
    assert_eq!(key.kind, KeyKindEnum::Release);
    assert_eq!(key.typed.as_str(), "Shift");
    assert_eq!((key.place.word, key.place.position), (1, 2));
    assert!(key.correction);
}

#[test]
fn a_text_that_is_no_letter_is_refused_by_its_field() {
    assert!(key("", "t").unwrap_err().contains("expected"));
    assert!(key("th", "t").unwrap_err().contains("expected"));
    assert!(key("t", "Enter").unwrap_err().contains("typed"));
}
