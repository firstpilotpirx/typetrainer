use serde_json::json;

use super::{LadderStartValueObject, steps};
use crate::lib_test::start_by_steps;

/// The steps of one line for "b" when the page names that mistake and shows that text.
fn read(name: &str, text: &str) -> Result<Option<LadderStartValueObject>, &'static str> {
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
