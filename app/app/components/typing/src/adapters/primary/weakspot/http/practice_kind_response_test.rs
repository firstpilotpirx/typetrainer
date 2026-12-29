use super::{PracticeKindEnum, PracticeKindResponse};

#[test]
fn every_kind_has_the_name_practice_takes() {
    let names = [
        PracticeKindEnum::Letters,
        PracticeKindEnum::Combinations,
        PracticeKindEnum::Words,
        PracticeKindEnum::Numbers,
        PracticeKindEnum::Symbols,
    ]
    .map(|kind| serde_json::to_value(PracticeKindResponse::from(kind)).unwrap());

    assert_eq!(
        names,
        ["letters", "combinations", "words", "numbers", "symbols"]
    );
}
