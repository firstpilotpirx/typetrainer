use super::{WeakKindValueObject, WeakRowValueObject};
use crate::core::domain::weakprogress::weak_state_enum::WeakStateEnum;

#[test]
fn the_first_rows_still_tell_how_many_there_are() {
    let row = |name: &str| WeakRowValueObject {
        name: name.to_owned(),
        then: 80_000,
        now: 80_000,
        state: WeakStateEnum::Same,
    };
    let mut kind = WeakKindValueObject {
        count: 2,
        rows: vec![row("a"), row("b")],
        ..WeakKindValueObject::default()
    };

    kind.cut(1);

    assert_eq!((kind.count, kind.rows), (2, vec![row("a")]));
}
