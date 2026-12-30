use std::cmp::Ordering;

use super::SamplesValueObject;

fn samples(right: u32, wrong: u32) -> SamplesValueObject {
    let mut sum = SamplesValueObject::default();
    for at in 0..right + wrong {
        sum.add(SamplesValueObject::one(at < right, []));
    }
    sum
}

#[test]
fn the_share_is_compared_without_rounding() {
    assert!(samples(95, 5).reaches(95));
    assert!(!samples(94, 5).reaches(95));
    assert_eq!(samples(1, 2).compare_share(samples(2, 4)), Ordering::Equal);
    assert_eq!(samples(1, 2).compare_share(samples(1, 1)), Ordering::Less);
}

#[test]
fn the_share_of_right_ones_and_the_mistakes() {
    let sum = samples(4, 1);

    assert_eq!(
        (sum.right_share(), sum.mistakes(), sum.all()),
        (80_000, 1, 5)
    );
    assert_eq!(SamplesValueObject::default().right_share(), 0);
}

#[test]
fn the_time_is_the_average_of_the_counted_ones() {
    let mut sum = SamplesValueObject::one(true, [100, 101]);
    sum.add(samples(3, 0));

    assert_eq!((sum.time_ms(), sum.time_us()), (Some(100), Some(100_500)));
    assert_eq!(samples(1, 0).time_ms(), None);
    assert_eq!(samples(1, 0).time_us(), None);
}

#[test]
fn speed_and_consistency_come_from_the_times() {
    let mut sum = SamplesValueObject::one(true, [200, 300]);
    assert_eq!(sum.speed(), Some(48_000));
    sum.add(SamplesValueObject::one(false, [400]));

    assert_eq!(sum.speed(), Some(40_000));
    // WHY: the mean is 300 and the deviation 81.65.
    assert_eq!(sum.consistency(), Some(72_784));
    assert_eq!(SamplesValueObject::one(true, [200]).consistency(), None);
    assert_eq!(samples(3, 0).speed(), None);
}
