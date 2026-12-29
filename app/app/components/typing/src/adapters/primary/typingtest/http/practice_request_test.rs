use serde_json::json;

use super::{PracticeKindEnum, PracticeRequest, choice};
use crate::core::domain::practice::practice_way_enum::PracticeWayEnum;

fn request(what: &str, capitals: bool) -> PracticeRequest {
    let body = json!({ "what": what, "group": "all", "chosen": ["r"], "capitals": capitals });
    serde_json::from_value(body).unwrap()
}

#[test]
fn every_field_reaches_the_choice() {
    let kinds = [
        ("letters", PracticeKindEnum::Letters),
        ("combinations", PracticeKindEnum::Combinations),
        ("words", PracticeKindEnum::Words),
        ("numbers", PracticeKindEnum::Numbers),
        ("symbols", PracticeKindEnum::Symbols),
    ];
    for (what, kind) in kinds {
        let choice = choice(Some(request(what, false))).unwrap().unwrap();

        assert_eq!((choice.kind(), choice.group()), (kind, "all"));
        assert_eq!(choice.chosen(), ["r"]);
        assert!(!choice.capitals());
    }
    let capitals = choice(Some(request("words", true))).unwrap().unwrap();
    assert!(capitals.capitals());
}

#[test]
fn the_way_is_random_unless_it_is_told() {
    let way = |by: &str| {
        let body =
            format!(r#"{{"what":"letters","group":"all","chosen":[],"capitals":false{by}}}"#);
        let request: PracticeRequest = serde_json::from_str(&body).unwrap();
        choice(Some(request)).unwrap().unwrap().way()
    };

    assert_eq!(way(""), PracticeWayEnum::Random);
    assert_eq!(way(r#","by":"random""#), PracticeWayEnum::Random);
    assert_eq!(way(r#","by":"mistakes""#), PracticeWayEnum::Mistakes);
}

#[test]
fn a_normal_test_has_no_choice() {
    assert_eq!(choice(None), Ok(None));
}

#[test]
fn capitals_for_numbers_are_refused_with_the_reason() {
    let refused = choice(Some(request("numbers", true)));

    assert!(refused.unwrap_err().contains("capital"));
}

#[test]
fn an_unknown_field_or_kind_is_refused() {
    let read = |body| serde_json::from_value::<PracticeRequest>(body).is_ok();

    assert!(!read(
        json!({ "what": "games", "group": "all", "chosen": [], "capitals": false })
    ));
    assert!(!read(json!({ "what": "words", "group": "all" })));
    assert!(!read(
        json!({ "what": "words", "group": "all", "chosen": [], "capitals": false, "more": 1 })
    ));
}
