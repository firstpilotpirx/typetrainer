use super::LayoutEnum;

#[test]
fn qwerty_is_the_normal_layout() {
    assert_eq!(LayoutEnum::default(), LayoutEnum::Qwerty);
}
