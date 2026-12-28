use super::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;

fn key(kind: KeyKindEnum, typed: &str) -> KeyEventValueObject {
    KeyEventValueObject {
        seq: 1,
        kind,
        at_ms: 0,
        expected: 't',
        typed: TypedKeyValueObject::from_text(typed).unwrap(),
        place: KeyPlaceValueObject {
            word: 0,
            position: 0,
        },
        correction: false,
    }
}

#[test]
fn only_a_press_of_the_expected_letter_is_right() {
    let judged = |kind, typed| {
        let key = key(kind, typed);
        (key.is_letter_press(), key.is_right_press())
    };

    assert_eq!(judged(KeyKindEnum::Press, "t"), (true, true));
    assert_eq!(judged(KeyKindEnum::Press, "x"), (true, false));
    assert_eq!(judged(KeyKindEnum::Press, "Backspace"), (false, false));
    assert_eq!(judged(KeyKindEnum::Release, "t"), (false, false));
}
