use super::{ChangePageSettingsRequest, PageSettingsValueObject};

fn read(text: &str) -> Option<PageSettingsValueObject> {
    let request = serde_json::from_str::<ChangePageSettingsRequest>(text).ok();
    request.map(PageSettingsValueObject::from)
}

#[test]
fn the_choice_is_read() {
    let settings = read(r#"{"enter_at_line_end":true}"#);

    assert!(settings.unwrap().enter_at_line_end);
}

#[test]
fn a_missing_or_unknown_field_is_refused() {
    assert_eq!(read("{}"), None);
    assert_eq!(read(r#"{"enter_at_line_end":true,"colour":1}"#), None);
}
