use super::{KeyboardEnum, KeyboardShapeResponse};

#[test]
fn a_keyboard_without_an_older_name_is_told_by_its_shape() {
    let [standard, small, wide, large, newer @ ..] = KeyboardEnum::ALL;

    for keyboard in newer {
        let told = serde_json::to_value(KeyboardShapeResponse::of(keyboard)).unwrap();
        assert_eq!(told, keyboard.name());
    }
    assert_eq!(
        [standard, small, wide, large].map(KeyboardShapeResponse::of),
        [None; 4]
    );
}
