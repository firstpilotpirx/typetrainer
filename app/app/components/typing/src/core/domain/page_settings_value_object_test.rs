use super::PageSettingsValueObject;

#[test]
fn a_line_ends_with_a_space_until_the_user_chose_enter() {
    assert!(!PageSettingsValueObject::default().enter_at_line_end);
}
