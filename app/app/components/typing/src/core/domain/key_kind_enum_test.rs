use super::KeyKindEnum;

#[test]
fn a_press_is_no_release() {
    assert_ne!(KeyKindEnum::Press, KeyKindEnum::Release);
}
