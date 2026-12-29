use super::{SpotListStateEnum, SpotListValueObject, WeakSpotValueObject};
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::lib_test::weak_combination;

fn list(judged: bool, names: &[&str]) -> SpotListValueObject {
    let samples = SamplesValueObject::one(false, []);
    let spots = names.iter().map(|name| weak_combination(name, samples));
    SpotListValueObject::from_ranked(judged, spots)
}

#[test]
fn three_spots_are_shown_without_doubled_combinations() {
    let list = list(true, &["th", "the", "ou", "h", "ing", "er"]);

    let names: Vec<&str> = list.spots().iter().map(WeakSpotValueObject::name).collect();
    assert_eq!(names, ["th", "ou", "ing"]);
}

#[test]
fn the_state_tells_no_weak_spot_from_too_few_samples() {
    assert_eq!(list(true, &["th"]).state(), SpotListStateEnum::Found);
    assert_eq!(list(true, &[]).state(), SpotListStateEnum::NoSpot);
    assert_eq!(list(false, &[]).state(), SpotListStateEnum::TooFew);
}
