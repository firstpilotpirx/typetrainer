use serde_json::json;

use super::{PageSettingsResponse, PageSettingsValueObject};

#[test]
fn every_choice_is_told() {
    for enter_at_line_end in [true, false] {
        let settings = PageSettingsValueObject { enter_at_line_end };

        let answer = serde_json::to_value(PageSettingsResponse::from(settings)).unwrap();

        assert_eq!(answer, json!({ "enter_at_line_end": enter_at_line_end }));
    }
}
