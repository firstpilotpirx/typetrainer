use jiff::civil::date;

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

#[test]
fn the_day_is_that_of_the_user() {
    for text in [
        "2026-01-31T00:30:00+14:00",
        "2026-01-31T23:30:00-05:00",
        "2026-01-31T08:30:00Z",
    ] {
        let time = StartTimeValueObject::from_text(text).unwrap();

        assert_eq!(time.day(), date(2026, 1, 31), "{text}");
    }
}
