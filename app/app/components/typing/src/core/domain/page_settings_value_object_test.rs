use super::PageSettingsValueObject;

#[test]
fn a_line_ends_with_a_space_until_the_user_chose_enter() {
    assert!(!PageSettingsValueObject::default().enter_at_line_end);
}

#[test]
fn no_keyboard_is_shown_below_the_text_until_the_user_chose_it() {
    let settings = PageSettingsValueObject::default();

    let shown = [settings.keyboard_in_lessons, settings.keyboard_in_tests];
    assert_eq!(shown, [false, false]);
}
