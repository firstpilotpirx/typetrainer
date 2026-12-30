use super::{FiguresValueObject, SamplesValueObject, WeightedResultValueObject};

fn test_at(speed: u32, weight: u32) -> WeightedResultValueObject {
    WeightedResultValueObject {
        speed,
        accuracy: speed + 1,
        consistency: speed + 2,
        weight,
    }
}

#[test]
fn long_and_short_test() {
    let figures =
        FiguresValueObject::of_tests(&[test_at(60_000, 60_000), test_at(40_000, 180_000)]);

    assert_eq!(
        figures,
        Some(FiguresValueObject {
            speed: Some(45_000),
            accuracy: 45_001,
            consistency: Some(45_002),
        })
    );
    assert_eq!(FiguresValueObject::of_tests(&[]), None);
}

#[test]
fn the_numbers_of_a_spot() {
    let tests = [
        SamplesValueObject::one(true, [200]),
        SamplesValueObject::one(false, []),
        SamplesValueObject::one(true, [400]),
        SamplesValueObject::one(true, []),
    ];

    // WHY: 300 ms on average are 40 words per minute; the deviation 100 is a third of it.
    assert_eq!(
        FiguresValueObject::of_spot(&tests),
        Some(FiguresValueObject {
            speed: Some(40_000),
            accuracy: 75_000,
            consistency: Some(66_667),
        })
    );
}

#[test]
fn a_spot_without_times_has_only_an_accuracy() {
    let untimed = SamplesValueObject::one(false, []);

    assert_eq!(
        FiguresValueObject::of_spot(&[untimed]),
        Some(FiguresValueObject {
            speed: None,
            accuracy: 0,
            consistency: None,
        })
    );
    assert_eq!(FiguresValueObject::of_spot(&[]), None);
}
