use super::FinalTextValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;

/// Presses at places of the text "aaa…".
fn right_letters(presses: &[(&str, u32)]) -> usize {
    let keys: Vec<KeyEventValueObject> = presses
        .iter()
        .map(|&(typed, position)| KeyEventValueObject {
            seq: 0,
            kind: KeyKindEnum::Press,
            at_ms: 0,
            expected: 'a',
            typed: TypedKeyValueObject::from_text(typed).unwrap(),
            place: KeyPlaceValueObject { word: 0, position },
            correction: false,
        })
        .collect();
    FinalTextValueObject::after(&keys).right_letters()
}

#[test]
fn only_right_letters_that_stay_in_the_text_count() {
    assert_eq!(right_letters(&[("a", 0), ("b", 1), ("a", 2)]), 2);
    assert_eq!(right_letters(&[("a", 0), ("Backspace", 0)]), 0);
    assert_eq!(right_letters(&[("b", 0), ("Backspace", 0), ("a", 0)]), 1);
}

#[test]
fn keys_without_a_letter_leave_the_text_as_it_is() {
    assert_eq!(right_letters(&[("a", 0), ("Shift", 0), ("Dead", 1)]), 1);
}
