use super::{PracticeChoiceValueObject, PracticeError, PracticeKindEnum, PracticeRecord};
use crate::lib_test::practice;

#[test]
fn every_kind_comes_back_from_its_record() {
    let kinds = [
        (PracticeKindEnum::Letters, "letters"),
        (PracticeKindEnum::Combinations, "combinations"),
        (PracticeKindEnum::Words, "words"),
        (PracticeKindEnum::Numbers, "numbers"),
        (PracticeKindEnum::Symbols, "symbols"),
    ];
    for (kind, name) in kinds {
        let choice = practice(kind, "all", &["r"]);
        let record = PracticeRecord::from(&choice);

        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(
            text,
            format!(r#"{{"what":"{name}","group":"all","chosen":["r"],"capitals":false}}"#)
        );
        assert_eq!(PracticeChoiceValueObject::try_from(record), Ok(choice));
    }
}

#[test]
fn capitals_are_kept_and_numbers_cannot_have_them() {
    let read = |what: &str| {
        let text = format!(r#"{{"what":"{what}","group":"all","chosen":[],"capitals":true}}"#);
        let record: PracticeRecord = serde_json::from_str(&text).unwrap();
        PracticeChoiceValueObject::try_from(record)
    };

    assert!(read("words").unwrap().capitals());
    assert_eq!(read("numbers"), Err(PracticeError::NoCapitals));
}
