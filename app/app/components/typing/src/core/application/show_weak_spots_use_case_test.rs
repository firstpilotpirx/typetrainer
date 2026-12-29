use super::ShowWeakSpotsUseCase;
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;

#[test]
fn without_a_test_there_are_too_few_samples() {
    let report = ShowWeakSpotsUseCase::new(<_>::default()).execute();

    assert_eq!(report.letters.state(), SpotListStateEnum::TooFew);
    assert_eq!(report.mixed_up, []);
}
