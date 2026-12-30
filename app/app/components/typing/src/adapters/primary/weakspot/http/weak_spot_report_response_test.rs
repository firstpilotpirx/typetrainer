use serde_json::json;

use super::{WeakSpotReportResponse, WeakSpotReportValueObject};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;

#[test]
fn every_card_keeps_its_place() {
    let told = |wanted: PracticeKindEnum| {
        let report = WeakSpotReportValueObject::new(
            |kinds| SpotListValueObject::from_ranked(kinds.contains(&wanted), []),
            Vec::new(),
        );
        serde_json::to_value(WeakSpotReportResponse::from(&report)).unwrap()
    };

    for (kind, card) in [
        (PracticeKindEnum::Letters, "letters"),
        (PracticeKindEnum::Combinations, "combinations"),
        (PracticeKindEnum::Words, "words"),
        (PracticeKindEnum::Symbols, "symbols"),
    ] {
        let report = told(kind);
        let cards = report.as_object().unwrap().iter();
        let judged = cards.filter(|(_, list)| list["state"] == "none");
        let judged: Vec<&String> = judged.map(|(name, _)| name).collect();
        assert_eq!(judged, [card]);
        assert_eq!(report["mixed_up"], json!([]));
    }
}
