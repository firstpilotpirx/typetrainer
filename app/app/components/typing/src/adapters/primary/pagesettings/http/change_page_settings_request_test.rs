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
fn the_keyboard_below_the_text_is_read_for_lessons_and_for_tests_apart() {
    let lessons = PageSettingsChangeValueObject {
        keyboard_in_lessons: Some(true),
        ..<_>::default()
    };
    let tests = PageSettingsChangeValueObject {
        keyboard_in_tests: Some(false),
        ..<_>::default()
    };

    assert_eq!(read(r#"{"keyboard_in_lessons":true}"#), Some(lessons));
    assert_eq!(read(r#"{"keyboard_in_tests":false}"#), Some(tests));
}

#[test]
fn every_keyboard_and_layout_is_read() {
    let keyboard = |id| read(&format!(r#"{{"keyboard":"{id}"}}"#)).and_then(|read| read.keyboard);
    let layout = |id| read(&format!(r#"{{"layout":"{id}"}}"#)).unwrap().layout;

    assert_eq!(
        KeyboardEnum::ALL.map(|one| keyboard(one.name())),
        KeyboardEnum::ALL.map(Some)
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
