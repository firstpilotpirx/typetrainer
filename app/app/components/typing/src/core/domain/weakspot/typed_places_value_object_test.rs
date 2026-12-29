use super::{TypedPlaceEnum, TypedPlacesValueObject};
use crate::lib_test::presses;

#[test]
fn only_the_first_of_wrong_letters_in_a_row_is_a_mistake() {
    let typed = TypedPlacesValueObject::after(&presses("their", "teir", 10));

    let places = [0, 1, 2, 3, 4].map(|position| typed.at(0, position));
    assert_eq!(
        places,
        [
            Some(TypedPlaceEnum::FirstTry(0)),
            Some(TypedPlaceEnum::Mistaken),
            Some(TypedPlaceEnum::Uncounted),
            Some(TypedPlaceEnum::Uncounted),
            None,
        ]
    );
    assert_eq!(typed.mistakes(), [('h', 'e')]);
}

#[test]
fn a_right_letter_or_a_correction_ends_the_slip() {
    let right_between = TypedPlacesValueObject::after(&presses("their", "txexr", 10));
    let corrected = TypedPlacesValueObject::after(&presses("their", "tx⌫yeir", 10));

    assert_eq!(right_between.mistakes(), [('h', 'x'), ('i', 'x')]);
    assert_eq!(corrected.mistakes(), [('h', 'x'), ('h', 'y')]);
}

#[test]
fn a_letter_typed_again_without_a_mistake_stays_right() {
    let typed = TypedPlacesValueObject::after(&presses("the", "th⌫he", 10));

    assert_eq!(typed.at(0, 1), Some(TypedPlaceEnum::TypedAgain));
}

#[test]
fn the_words_are_counted_up_to_the_last_typed_one() {
    let two = TypedPlacesValueObject::after(&presses("a b c", "a b", 10));

    assert_eq!(two.words(), 2);
    assert_eq!(TypedPlacesValueObject::default().words(), 0);
}
