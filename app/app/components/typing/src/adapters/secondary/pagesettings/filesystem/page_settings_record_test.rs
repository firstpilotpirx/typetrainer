use super::{PageSettingsRecord, PageSettingsValueObject};

#[test]
fn every_choice_comes_back_from_its_text() {
    for enter_at_line_end in [true, false] {
        let settings = PageSettingsValueObject { enter_at_line_end };

        let text = serde_norway::to_string(&PageSettingsRecord::from(settings)).unwrap();

        assert_eq!(text, format!("enter_at_line_end: {enter_at_line_end}\n"));
        let record: PageSettingsRecord = serde_norway::from_str(&text).unwrap();
        assert_eq!(PageSettingsValueObject::from(record), settings);
    }
}

#[test]
fn an_unknown_choice_is_refused() {
    let text = "enter_at_line_end: true\ncolour: red";

    assert!(serde_norway::from_str::<PageSettingsRecord>(text).is_err());
}
