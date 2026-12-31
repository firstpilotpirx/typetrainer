use super::{LadderChoiceEnum, LadderWishEnum, PracticeKindEnum, StartMistakePracticeRequest};
use crate::lib_test::{KINDS, length, spot};

fn choice(wish: &str) -> Result<LadderChoiceEnum, &'static str> {
    let body = format!(r#"{{"seconds":300{wish}}}"#);
    let request: StartMistakePracticeRequest = serde_json::from_str(&body).unwrap();
    request.wish().map(|(_, choice)| choice)
}

#[test]
fn every_choice_reaches_the_wish() {
    let of = |name: &str| choice(&format!(r#","of":"{name}""#));

    assert_eq!(of("all"), Ok(LadderChoiceEnum::Worst(LadderWishEnum::All)));
    for (name, kind) in KINDS {
        let worst = LadderChoiceEnum::Worst(LadderWishEnum::Kind(kind));
        assert_eq!(of(name), Ok(worst));
    }
}

#[test]
fn named_mistakes_reach_the_wish() {
    let named = choice(r#","spots":[{"what":"letters","name":"b"}]"#);

    let b = spot(PracticeKindEnum::Letters, "b");
    assert_eq!(named, Ok(LadderChoiceEnum::Named(vec![b])));
}

#[test]
fn exactly_one_way_says_what_to_practise() {
    let reason = "either of or spots says what to practise";

    assert_eq!(choice(""), Err(reason));
    assert_eq!(choice(r#","of":"all","spots":[]"#), Err(reason));
}

#[test]
fn only_a_length_a_test_can_have_is_taken() {
    let wish = |seconds: u16| {
        let body = format!(r#"{{"seconds":{seconds},"of":"all"}}"#);
        let request: StartMistakePracticeRequest = serde_json::from_str(&body).unwrap();
        request.wish()
    };

    assert_eq!(wish(300).unwrap().0, length(300));
    assert!(wish(301).unwrap_err().contains("from 10 to 300"));
}
