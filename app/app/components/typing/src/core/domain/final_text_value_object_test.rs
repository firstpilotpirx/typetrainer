use super::{FinalTextValueObject, KeyEventValueObject};
use crate::lib_test::{press, typed};

/// Presses at places of the text "ttt…".
fn right_letters(presses: &[(&str, u32)]) -> usize {
    let keys: Vec<KeyEventValueObject> = presses
        .iter()
        .map(|&(text, position)| KeyEventValueObject {
            typed: typed(text),
            ..press(position)
        })
        .collect();
    FinalTextValueObject::after(&keys).right_letters()
}

#[test]
fn only_right_letters_that_stay_in_the_text_count() {
    assert_eq!(right_letters(&[("t", 0), ("b", 1), ("t", 2)]), 2);
    assert_eq!(right_letters(&[("t", 0), ("Backspace", 0)]), 0);
    assert_eq!(right_letters(&[("b", 0), ("Backspace", 0), ("t", 0)]), 1);
}

#[test]
fn keys_without_a_letter_leave_the_text_as_it_is() {
    assert_eq!(right_letters(&[("t", 0), ("Shift", 0), ("Dead", 1)]), 1);
}
