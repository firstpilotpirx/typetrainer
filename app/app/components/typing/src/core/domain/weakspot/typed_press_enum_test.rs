use super::TypedPressEnum;
use crate::lib_test::{presses, typed};

fn kinds(text: &str, written: &str, shift_at: Option<usize>) -> Vec<TypedPressEnum> {
    let mut keys = presses(text, written, 1);
    if let Some(at) = shift_at {
        keys[at].typed = typed("Shift");
    }
    TypedPressEnum::each(&keys).map(|(_, did)| did).collect()
}

#[test]
fn a_right_letter_or_a_backspace_ends_a_row_of_wrong_ones() {
    use TypedPressEnum::{Erased, Following, Mistake, Right};

    assert_eq!(
        kinds("abcde", "xxcx⌫xe", None),
        [Mistake, Following, Right, Mistake, Erased, Mistake, Right]
    );
}

#[test]
fn a_key_without_a_letter_does_not_end_the_row() {
    use TypedPressEnum::{Following, Mistake, Named};

    assert_eq!(kinds("abc", "xxx", Some(1)), [Mistake, Named, Following]);
}
