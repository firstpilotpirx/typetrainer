use super::{KeyboardEnum, LayoutEnum, PageSettingsRecord, PageSettingsValueObject};

fn read(text: &str) -> PageSettingsValueObject {
    serde_norway::from_str::<PageSettingsRecord>(text)
        .unwrap()
        .into()
}

#[test]
fn every_choice_comes_back_from_its_text() {
    for (keyboard, layout, written) in [
        (
            KeyboardEnum::Standard,
            LayoutEnum::Qwerty,
            "keyboard: standard\nlayout: qwerty\n",
        ),
        (
            KeyboardEnum::Dactyl3x5,
            LayoutEnum::Colemak,
            "keyboard: dactyl_3x5\nlayout: colemak\n",
        ),
        (
            KeyboardEnum::Dactyl3x6,
            LayoutEnum::ColemakDh,
            "keyboard: dactyl_3x6\nlayout: colemak_dh\n",
        ),
        (
            KeyboardEnum::Dactyl4x6,
            LayoutEnum::Dvorak,
            "keyboard: dactyl_4x6\nlayout: dvorak\n",
        ),
    ] {
        let settings = PageSettingsValueObject {
            enter_at_line_end: true,
            keyboard,
            layout,
        };

        let text = serde_norway::to_string(&PageSettingsRecord::from(settings)).unwrap();

        assert_eq!(text, format!("enter_at_line_end: true\n{written}"));
        assert_eq!(read(&text), settings);
    }
}

#[test]
fn a_missing_or_unknown_value_is_not_chosen_and_the_others_stay() {
    let enter = PageSettingsValueObject {
        enter_at_line_end: true,
        ..<_>::default()
    };

    assert_eq!(read("enter_at_line_end: true"), enter);
    assert_eq!(
        read("enter_at_line_end: true\nkeyboard: ball\nlayout: [1]"),
        enter
    );
}

#[test]
fn an_unknown_choice_is_refused() {
    let text = "enter_at_line_end: true\ncolour: red";

    assert!(serde_norway::from_str::<PageSettingsRecord>(text).is_err());
}
