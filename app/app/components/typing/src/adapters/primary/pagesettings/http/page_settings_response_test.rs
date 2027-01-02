use serde_json::json;

use super::{KeyboardEnum, LayoutEnum, PageSettingsResponse, PageSettingsValueObject};

#[test]
fn every_choice_is_told() {
    for (settings, told) in [
        (
            (true, KeyboardEnum::Standard, LayoutEnum::Qwerty),
            ["standard", "qwerty"],
        ),
        (
            (false, KeyboardEnum::Dactyl3x5, LayoutEnum::Colemak),
            ["dactyl_3x5", "colemak"],
        ),
        (
            (false, KeyboardEnum::Dactyl3x6, LayoutEnum::ColemakDh),
            ["dactyl_3x6", "colemak_dh"],
        ),
    ] {
        let (enter_at_line_end, keyboard, layout) = settings;
        let settings = PageSettingsValueObject {
            enter_at_line_end,
            keyboard,
            layout,
        };

        let answer = serde_json::to_value(PageSettingsResponse::from(settings)).unwrap();

        let [keyboard, layout] = told;
        assert_eq!(
            answer,
            json!({ "enter_at_line_end": enter_at_line_end, "keyboard": keyboard, "layout": layout })
        );
    }
}

#[test]
fn a_layout_the_older_field_cannot_name_is_told_beside_it() {
    let settings = PageSettingsValueObject {
        enter_at_line_end: false,
        keyboard: KeyboardEnum::Dactyl4x6,
        layout: LayoutEnum::Dvorak,
    };

    let answer = serde_json::to_value(PageSettingsResponse::from(settings)).unwrap();

    let keyboard = "dactyl_4x6";
    assert_eq!(
        answer,
        json!({ "enter_at_line_end": false, "keyboard": keyboard, "layout": "qwerty", "letter_layout": "dvorak" })
    );
}
