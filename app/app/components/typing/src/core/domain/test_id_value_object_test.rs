use super::TestIdValueObject;

#[test]
fn an_id_holds_both_numbers_at_full_width() {
    let id = TestIdValueObject::from_numbers(1, 0xab);

    assert_eq!(id.as_str(), "000000000000000100000000000000ab");
    assert_eq!(TestIdValueObject::from_text(id.as_str()), Some(id));
}

#[test]
fn a_text_that_is_no_id_is_refused() {
    for text in [
        "",
        "ab",
        "000000000000000100000000000000AB",
        "../00000000000100000000000000ab/",
    ] {
        assert_eq!(TestIdValueObject::from_text(text), None, "{text}");
    }
}
