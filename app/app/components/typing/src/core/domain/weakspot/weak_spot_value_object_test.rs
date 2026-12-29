use super::{PracticeKindEnum, SamplesValueObject, SpotKeyValueObject, WeakSpotValueObject};

const TIME_MS: u32 = 120;

fn spot(kind: PracticeKindEnum, name: &str) -> WeakSpotValueObject {
    WeakSpotValueObject::new(
        SpotKeyValueObject::new(kind, name.to_owned()),
        SamplesValueObject::one(false, []),
        SamplesValueObject::one(true, [TIME_MS]),
    )
}

#[test]
fn a_spot_shows_the_given_share_and_the_time_of_all_samples() {
    let spot = spot(PracticeKindEnum::Letters, "r");

    assert_eq!((spot.right(), spot.delay_ms()), (0, Some(TIME_MS)));
}

#[test]
fn a_combination_belongs_to_the_group_of_its_size() {
    assert_eq!(spot(PracticeKindEnum::Combinations, "ing").group(), "3");
    assert_eq!(spot(PracticeKindEnum::Words, "ing").group(), "all");
}

#[test]
fn only_combinations_double_each_other() {
    let doubled = |kind, one, other| spot(kind, one).doubles(&spot(kind, other));

    assert!(doubled(PracticeKindEnum::Combinations, "th", "the"));
    assert!(doubled(PracticeKindEnum::Combinations, "the", "th"));
    assert!(!doubled(PracticeKindEnum::Combinations, "th", "he"));
    assert!(!doubled(PracticeKindEnum::Words, "a", "at"));
}
