use super::LayoutEnum;

#[test]
fn qwerty_is_the_normal_layout() {
    assert_eq!(LayoutEnum::default(), LayoutEnum::Qwerty);
}

#[test]
fn the_layouts_are_named_for_the_kept_choices() {
    let named = LayoutEnum::ALL.map(LayoutEnum::name);

    assert_eq!(named, ["qwerty", "colemak", "colemak_dh"]);
}
