use super::KeyboardEnum;

#[test]
fn an_ordinary_keyboard_is_the_normal_one() {
    assert_eq!(KeyboardEnum::default(), KeyboardEnum::Standard);
}
