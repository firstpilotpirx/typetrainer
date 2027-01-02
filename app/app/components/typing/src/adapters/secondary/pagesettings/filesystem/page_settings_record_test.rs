use super::{KeyboardEnum, LayoutEnum, PageSettingsRecord, PageSettingsValueObject};

fn read(text: &str) -> PageSettingsValueObject {
    serde_norway::from_str::<PageSettingsRecord>(text)
        .unwrap()
        .into()
}

fn written(settings: PageSettingsValueObject) -> String {
    serde_norway::to_string(&PageSettingsRecord::from(settings)).unwrap()
}

#[test]
fn every_choice_comes_back_from_its_text() {
    for (keyboard, layout, names) in [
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
            KeyboardEnum::Totem,
            LayoutEnum::Dvorak,
            "keyboard: totem\nlayout: dvorak\n",
        ),
    ] {
        let settings = PageSettingsValueObject {
            enter_at_line_end: true,
            keyboard,
            layout,
            keyboard_in_lessons: true,
            keyboard_in_tests: false,
        };

        let text = written(settings);

        let shown = "keyboard_in_lessons: true\nkeyboard_in_tests: false\n";
        assert_eq!(text, format!("enter_at_line_end: true\n{names}{shown}"));
        assert_eq!(read(&text), settings);
    }
}

#[test]
fn every_keyboard_comes_back_from_its_text() {
    let kept = |keyboard| {
        let settings = PageSettingsValueObject {
            keyboard,
            ..<_>::default()
        };
        read(&written(settings)).keyboard
    };

    assert_eq!(KeyboardEnum::ALL.map(kept), KeyboardEnum::ALL);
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
