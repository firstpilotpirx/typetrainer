use super::StartTimeValueObject;

#[test]
fn a_time_with_its_offset_is_kept_as_written() {
    for text in ["2026-01-31T09:30:00.125+01:00", "2026-01-31T08:30:00Z"] {
        let time = StartTimeValueObject::from_text(text).unwrap();

        assert_eq!(time.as_str(), text);
    }
}

#[test]
fn a_time_without_an_offset_is_refused() {
    for text in ["2026-01-31T09:30:00", "yesterday", ""] {
        assert_eq!(StartTimeValueObject::from_text(text), None, "{text:?}");
    }
}
