use super::SpreadValueObject;

#[test]
fn the_sums_of_some_numbers() {
    let expected = SpreadValueObject {
        count: 2,
        sum: 4,
        squares: 10,
    };

    assert_eq!(SpreadValueObject::of(&[3, 1]), expected);
}
