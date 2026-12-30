use super::TypedPlaceEnum;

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
