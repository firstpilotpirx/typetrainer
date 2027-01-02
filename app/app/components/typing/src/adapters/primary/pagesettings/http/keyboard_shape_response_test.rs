use super::{KeyboardEnum, KeyboardShapeResponse};

#[test]
fn every_keyboard_is_told_by_its_name() {
    for keyboard in KeyboardEnum::ALL {
        let told = serde_json::to_value(KeyboardShapeResponse::from(keyboard)).unwrap();

        assert_eq!(told, keyboard.name());
    }
}
