use super::SettingsTextToPlaceMapper;
use crate::core::domain::source_place_value_object::SourcePlaceValueObject;

const TEXT: &str = "# mine\nport : abc # x\n\"network\": no way\nwords_file:\n  - a\nend: #\n";

fn numbers(place: &SourcePlaceValueObject) -> (usize, usize, usize) {
    (place.line, place.column, place.length)
}

#[test]
fn finds_the_name_of_a_setting() {
    let places = SettingsTextToPlaceMapper::new(TEXT);

    assert_eq!(numbers(&places.name("port")), (2, 1, 4));
    assert_eq!(numbers(&places.name("network")), (3, 2, 7));
    assert_eq!(places.name("port").code, "port : abc # x");
}

#[test]
fn finds_the_value_without_its_comment() {
    let places = SettingsTextToPlaceMapper::new(TEXT);

    assert_eq!(numbers(&places.value("port")), (2, 8, 3));
    assert_eq!(numbers(&places.value("network")), (3, 12, 6));
}

#[test]
fn points_at_the_name_when_the_value_is_on_other_lines() {
    let places = SettingsTextToPlaceMapper::new(TEXT);

    assert_eq!(numbers(&places.value("words_file")), (4, 1, 10));
    assert_eq!(numbers(&places.value("end")), (6, 1, 3));
}

#[test]
fn points_at_the_first_real_line_when_no_line_starts_with_the_name() {
    let places = SettingsTextToPlaceMapper::new("# mine\n{port: abc}\n");

    assert_eq!(numbers(&places.name("port")), (2, 1, 11));
    assert_eq!(numbers(&places.value("port")), (2, 1, 11));
}

#[test]
fn does_not_take_a_longer_name_for_the_setting() {
    let places = SettingsTextToPlaceMapper::new("ports: 1\nport:x\nport: 2\n");

    assert_eq!(places.name("port").line, 3);
}

#[test]
fn keeps_a_position_inside_the_text() {
    let places = SettingsTextToPlaceMapper::new("ab\ncd\n");

    assert_eq!(numbers(&places.position(1, 2)), (1, 2, 1));
    assert_eq!(numbers(&places.position(1, 9)), (1, 3, 1));
    assert_eq!(numbers(&places.position(3, 1)), (2, 3, 1));
    assert_eq!(
        numbers(&SettingsTextToPlaceMapper::new("").position(1, 1)),
        (1, 1, 1)
    );
}
