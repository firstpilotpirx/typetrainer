use super::{PracticeKindEnum, SpotListValueObject, WeakSpotReportValueObject};
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;

#[test]
fn digits_and_symbols_share_a_card() {
    let report = WeakSpotReportValueObject::new(
        |kinds| SpotListValueObject::from_ranked(kinds.contains(&PracticeKindEnum::Numbers), []),
        Vec::new(),
        Vec::new(),
    );

    assert_eq!(report.symbols.state(), SpotListStateEnum::NoSpot);
    assert_eq!(report.letters.state(), SpotListStateEnum::TooFew);
    assert_eq!(report.combinations, report.words);
    assert_eq!(report.mixed_up, []);
    assert_eq!(report.keyboard_letters, []);
}
