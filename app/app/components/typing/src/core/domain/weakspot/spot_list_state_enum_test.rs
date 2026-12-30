use super::SpotListStateEnum;

#[test]
fn no_spot_and_too_few_samples_differ() {
    assert_ne!(SpotListStateEnum::NoSpot, SpotListStateEnum::TooFew);
}
