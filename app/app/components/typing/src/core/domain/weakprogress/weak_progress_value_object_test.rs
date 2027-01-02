use super::{WeakKindValueObject, WeakProgressValueObject};
use crate::core::domain::weakprogress::weak_row_value_object::WeakRowValueObject;
use crate::core::domain::weakprogress::weak_state_enum::WeakStateEnum;

#[test]
fn every_kind_is_cut() {
    let kind = WeakKindValueObject {
        count: 1,
        rows: vec![WeakRowValueObject {
            name: "a".to_owned(),
            then: 80_000,
            now: 80_000,
            state: WeakStateEnum::Same,
        }],
        ..WeakKindValueObject::default()
    };
    let all = WeakProgressValueObject {
        letters: kind.clone(),
        combinations: kind.clone(),
        words: kind,
    };

    let none = all.first(0);

    let left = [none.letters, none.combinations, none.words].map(|kind| kind.rows.len());
    assert_eq!(left, [0, 0, 0]);
}
