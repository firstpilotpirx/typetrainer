use serde_json::{Value, json};

use super::{KeyboardEnum, LayoutEnum, PageSettingsResponse, PageSettingsValueObject};

fn told(settings: PageSettingsValueObject) -> Value {
    serde_json::to_value(PageSettingsResponse::from(settings)).unwrap()
}

#[test]
fn every_choice_is_told() {
    for (settings, told_as) in [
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

        let answer = told(PageSettingsValueObject {
            enter_at_line_end,
            keyboard,
            layout,
            keyboard_in_lessons: enter_at_line_end,
            keyboard_in_tests: !enter_at_line_end,
        });

        let [keyboard, layout] = told_as;
        assert_eq!(
            answer,
            json!({
                "enter_at_line_end": enter_at_line_end,
                "keyboard": keyboard,
                "layout": layout,
                "keyboard_in_lessons": enter_at_line_end,
                "keyboard_in_tests": !enter_at_line_end,
            })
        );
    }
}

#[test]
fn what_the_older_fields_cannot_name_is_told_beside_them() {
    let layout = told(PageSettingsValueObject {
        keyboard: KeyboardEnum::Dactyl4x6,
        layout: LayoutEnum::Dvorak,
        ..<_>::default()
    });
    let keyboard = told(PageSettingsValueObject {
        keyboard: KeyboardEnum::Totem,
        ..<_>::default()
    });

    assert_eq!(layout["keyboard"], "dactyl_4x6");
    assert_eq!(layout["layout"], "qwerty");
    assert_eq!(layout["letter_layout"], "dvorak");
    assert_eq!(layout.get("keyboard_shape"), None);
    assert_eq!(keyboard["keyboard"], "standard");
    assert_eq!(keyboard["keyboard_shape"], "totem");
    assert_eq!(keyboard.get("letter_layout"), None);
}
