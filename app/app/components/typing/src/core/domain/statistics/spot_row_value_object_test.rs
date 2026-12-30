use super::SpotRowValueObject;

#[test]
fn rows_with_another_speed_differ() {
    let row = SpotRowValueObject {
        name: "r".to_owned(),
        right: 88_000,
        speed: Some(40_000),
    };
    let untimed = SpotRowValueObject {
        speed: None,
        ..row.clone()
    };

    assert_ne!(row, untimed);
}
