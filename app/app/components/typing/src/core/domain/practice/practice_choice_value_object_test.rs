use super::{PracticeChoiceValueObject, PracticeError, PracticeKindEnum};

fn with_capitals(kind: PracticeKindEnum) -> Result<PracticeChoiceValueObject, PracticeError> {
    PracticeChoiceValueObject::new(kind, "all".to_owned(), vec!["r".to_owned()], true)
}

#[test]
fn a_choice_tells_what_to_train() {
    let choice = with_capitals(PracticeKindEnum::Letters).unwrap();

    assert_eq!(choice.kind(), PracticeKindEnum::Letters);
    assert_eq!(choice.group(), "all");
    assert_eq!(choice.chosen(), ["r"]);
    assert!(choice.capitals());
}

#[test]
fn no_capitals_for_numbers_and_symbols() {
    for kind in [PracticeKindEnum::Numbers, PracticeKindEnum::Symbols] {
        assert_eq!(with_capitals(kind), Err(PracticeError::NoCapitals));
    }
}
