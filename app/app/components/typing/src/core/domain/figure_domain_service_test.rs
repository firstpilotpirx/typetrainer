use super::{FigureDomainService, SpreadValueObject};

#[test]
fn forty_words_per_minute_are_300_milliseconds_a_letter() {
    assert_eq!(FigureDomainService::speed(1, 300), Some(40_000));
    assert_eq!(FigureDomainService::speed(1, 0), None);
}

#[test]
fn a_share_is_rounded_down() {
    assert_eq!(FigureDomainService::share(2, 3), Some(66_666));
    assert_eq!(FigureDomainService::share(0, 0), None);
}

#[test]
fn the_consistency_falls_as_the_numbers_spread() {
    let of = |numbers: &[u128]| FigureDomainService::consistency(SpreadValueObject::of(numbers));

    assert_eq!(of(&[2, 2, 2]), Some(100_000));
    assert_eq!(of(&[3, 1]), Some(50_000));
    assert_eq!(of(&[9, 0, 0]), Some(0));
    assert_eq!(of(&[0, 0]), None);
}
