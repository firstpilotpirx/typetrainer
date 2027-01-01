use super::{TypedPlaceEnum, TypedPressEnum};

#[test]
fn a_right_letter_does_not_undo_a_mistake() {
    let after = |before| TypedPlaceEnum::after_right(before, 7);

    assert_eq!(after(None), TypedPlaceEnum::FirstTry(7));
    assert_eq!(
        after(Some(TypedPlaceEnum::Mistaken)),
        TypedPlaceEnum::Mistaken
    );
    assert_eq!(
        after(Some(TypedPlaceEnum::Uncounted)),
        TypedPlaceEnum::TypedAgain
    );
}

#[test]
fn only_the_first_try_has_a_time() {
    assert_eq!(TypedPlaceEnum::FirstTry(7).first_try_ms(), Some(7));
    assert_eq!(TypedPlaceEnum::TypedAgain.first_try_ms(), None);
}

#[test]
fn only_a_letter_changes_a_place() {
    let after = |before, did| TypedPlaceEnum::after(before, did, 7);
    let (mistaken, uncounted) = (TypedPlaceEnum::Mistaken, TypedPlaceEnum::Uncounted);

    assert_eq!(after(None, TypedPressEnum::Mistake), Some(mistaken));
    assert_eq!(after(None, TypedPressEnum::Following), Some(uncounted));
    assert_eq!(
        after(Some(mistaken), TypedPressEnum::Following),
        Some(mistaken)
    );
    assert_eq!(
        after(Some(uncounted), TypedPressEnum::Right),
        Some(TypedPlaceEnum::TypedAgain)
    );
    for did in [TypedPressEnum::Erased, TypedPressEnum::Named] {
        assert_eq!(after(None, did), None);
        assert_eq!(after(Some(mistaken), did), Some(mistaken));
    }
}
