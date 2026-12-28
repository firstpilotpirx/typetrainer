use super::{KeyEventValueObject, KeyKindEnum};
use crate::lib_test::{press, typed};

#[test]
fn only_a_press_of_the_expected_letter_is_right() {
    let judged = |kind, text| {
        let key = KeyEventValueObject {
            kind,
            typed: typed(text),
            ..press(1)
        };
        (key.is_letter_press(), key.is_right_press())
    };

    assert_eq!(judged(KeyKindEnum::Press, "t"), (true, true));
    assert_eq!(judged(KeyKindEnum::Press, "x"), (true, false));
    assert_eq!(judged(KeyKindEnum::Press, "Backspace"), (false, false));
    assert_eq!(judged(KeyKindEnum::Release, "t"), (false, false));
}
