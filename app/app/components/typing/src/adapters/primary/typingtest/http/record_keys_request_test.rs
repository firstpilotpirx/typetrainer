use serde_json::json;

use super::{RecordKeysRequest, batch};

fn request(numbers: &[u32], typed: &str) -> RecordKeysRequest {
    let keys: Vec<_> = numbers
        .iter()
        .map(|seq| {
            json!({
                "seq": seq, "kind": "press", "at_ms": 0, "expected": "t", "typed": typed,
                "word": 0, "position": 0, "correction": false,
            })
        })
        .collect();
    serde_json::from_value(json!({ "keys": keys })).unwrap()
}

#[test]
fn keys_can_come_without_a_start() {
    let request = request(&[1, 2], "t");

    assert!(request.start.is_none());
    assert!(!batch(request.keys).unwrap().is_empty());
}

#[test]
fn wrong_keys_make_no_batch() {
    let refused = |numbers, typed| batch(request(numbers, typed).keys).unwrap_err();

    assert!(refused(&[2, 1], "t").contains("seq"));
    assert!(refused(&[1], "Enter").contains("typed"));
}
