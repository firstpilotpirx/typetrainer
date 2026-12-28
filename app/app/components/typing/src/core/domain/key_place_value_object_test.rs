use super::KeyPlaceValueObject;

#[test]
fn the_same_position_in_another_word_is_another_place() {
    let first = KeyPlaceValueObject {
        word: 0,
        position: 1,
    };
    let second = KeyPlaceValueObject {
        word: 1,
        position: 1,
    };

    assert_ne!(first, second);
}
