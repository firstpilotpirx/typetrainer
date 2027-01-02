use serde_json::{Value, json};

use super::{LadderStartValueObject, steps};
use crate::LayoutEnum;
use crate::lib_test::start_by_steps;

/// The steps of one line for "b" when the page names that mistake and shows that text.
fn read(name: &str, text: &str) -> Result<Option<LadderStartValueObject>, String> {
    let body = json!({
        "spots": [{ "what": "letters", "name": name }],
        "lines": [{ "what": "letters", "name": "b", "step": "keys", "words": ["bnbn", "nbnb"] }],
    });
    let words: Vec<String> = text.split(' ').map(str::to_owned).collect();
    steps(serde_json::from_value(body).unwrap(), &words)
}

#[test]
fn the_steps_fit_their_text() {
    let expected = start_by_steps(&["bnbn nbnb"]).steps;

    assert_eq!(read("b", "bnbn nbnb"), Ok(expected));
    assert_eq!(steps(None, &["their".to_owned()]), Ok(None));
}

#[test]
fn steps_of_another_text_or_mistake_are_refused() {
    assert!(read("b", "bnbn").unwrap_err().contains("words"));
    assert!(read("n", "bnbn nbnb").unwrap_err().contains("spots"));
}

#[test]
fn a_lesson_is_of_one_kind_and_only_some_kinds_have_capitals() {
    let read = |kinds: [&str; 2], lesson: Value| {
        let spots = kinds.map(|what| json!({ "what": what, "name": "7" }));
        let line = json!({ "what": kinds[0], "name": "7", "step": "keys", "words": ["71"] });
        let body = json!({ "spots": spots, "lines": [line], "lesson": lesson });
        steps(serde_json::from_value(body).unwrap(), &["71".to_owned()])
    };
    let (digits, both) = (["numbers"; 2], ["letters", "numbers"]);

    let mix = read(digits, json!({ "capitals": false, "mix": "all" }));
    let mark = mix.unwrap().unwrap().lesson.unwrap();
    assert_eq!((mark.capitals, mark.mix.as_deref()), (false, Some("all")));
    let capitals = read(digits, json!({ "capitals": true }));
    assert!(capitals.unwrap_err().contains("capital"));
    let two_kinds = read(both, json!({ "capitals": false }));
    assert!(two_kinds.unwrap_err().contains("one kind"));
    assert!(read(both, Value::Null).is_ok());
}

#[test]
fn only_steps_of_a_letter_take_the_layout() {
    let layout_of = |what: &str| {
        let line = json!({ "what": what, "name": "b", "step": "keys", "words": ["bn"] });
        let body = json!({
            "spots": [{ "what": what, "name": "b" }],
            "lines": [line],
            "layout": "dvorak",
        });
        let read = steps(serde_json::from_value(body).unwrap(), &["bn".to_owned()]);
        read.unwrap().unwrap().layout
    };

    assert_eq!(layout_of("letters"), Some(LayoutEnum::Dvorak));
    assert_eq!(layout_of("words"), None);
}
