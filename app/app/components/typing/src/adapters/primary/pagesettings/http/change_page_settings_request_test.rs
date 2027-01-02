use super::{ChangePageSettingsRequest, KeyboardEnum, LayoutEnum, PageSettingsChangeValueObject};

fn read(text: &str) -> Option<PageSettingsChangeValueObject> {
    let request = serde_json::from_str::<ChangePageSettingsRequest>(text).ok();
    request.map(PageSettingsChangeValueObject::from)
}

#[test]
fn a_choice_is_read_and_the_others_are_left_out() {
    let enter = PageSettingsChangeValueObject {
        enter_at_line_end: Some(true),
        ..<_>::default()
    };

    assert_eq!(read(r#"{"enter_at_line_end":true}"#), Some(enter));
    assert_eq!(read("{}"), Some(<_>::default()));
}

#[test]
fn every_keyboard_and_layout_is_read() {
    let keyboard = |id| read(&format!(r#"{{"keyboard":"{id}"}}"#)).unwrap().keyboard;
    let layout = |id| read(&format!(r#"{{"layout":"{id}"}}"#)).unwrap().layout;

    assert_eq!(
        ["standard", "dactyl_3x5", "dactyl_3x6", "dactyl_4x6"].map(keyboard),
        [
            KeyboardEnum::Standard,
            KeyboardEnum::Dactyl3x5,
            KeyboardEnum::Dactyl3x6,
            KeyboardEnum::Dactyl4x6,
        ]
        .map(Some)
    );
    assert_eq!(
        ["qwerty", "colemak", "colemak_dh", "dvorak"].map(layout),
        [
            LayoutEnum::Qwerty,
            LayoutEnum::Colemak,
            LayoutEnum::ColemakDh,
            LayoutEnum::Dvorak,
        ]
        .map(Some)
    );
}

#[test]
fn an_unknown_field_or_value_is_refused() {
    assert_eq!(read(r#"{"enter_at_line_end":true,"colour":1}"#), None);
    assert_eq!(read(r#"{"keyboard":"ball"}"#), None);
}
