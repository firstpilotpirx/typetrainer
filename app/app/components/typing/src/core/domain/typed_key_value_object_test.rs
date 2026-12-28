use super::TypedKeyValueObject;

fn key(text: &str) -> TypedKeyValueObject {
    TypedKeyValueObject::from_text(text).unwrap()
}

#[test]
fn one_letter_of_any_layout_is_a_letter() {
    for (text, letter) in [("a", 'a'), (" ", ' '), ("ж", 'ж')] {
        assert_eq!(key(text).letter(), Some(letter));
        assert_eq!(key(text).as_str(), text);
    }
}

#[test]
fn a_named_key_gives_no_letter() {
    for name in [
        "Backspace",
        "Dead",
        "Shift",
        "Control",
        "Alt",
        "Meta",
        "Other",
    ] {
        assert_eq!(key(name).letter(), None);
        assert_eq!(key(name).is_backspace(), name == "Backspace");
    }
}

#[test]
fn any_other_text_is_no_key() {
    for text in ["", "ab", "Enter", "\n"] {
        assert_eq!(TypedKeyValueObject::from_text(text), None, "{text:?}");
    }
}
