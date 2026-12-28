use super::SourcePlaceValueObject;

fn parts(column: usize, length: usize) -> (String, String, String) {
    SourcePlaceValueObject {
        line: 1,
        column,
        length,
        code: "é: abc # x".to_owned(),
    }
    .parts()
}

#[test]
fn splits_the_line_around_the_place() {
    assert_eq!(
        parts(4, 3),
        ("é: ".to_owned(), "abc".to_owned(), " # x".to_owned())
    );
}

#[test]
fn has_no_fault_text_after_the_end_of_the_line() {
    assert_eq!(
        parts(11, 1),
        ("é: abc # x".to_owned(), String::new(), String::new())
    );
}
