use super::{FiguresValueObject, ProgressPointValueObject, SlotEnum};

#[test]
fn points_of_other_slots_differ() {
    let point = ProgressPointValueObject {
        from: "2026-06-01".to_owned(),
        slot: SlotEnum::Day,
        figures: FiguresValueObject {
            speed: None,
            accuracy: 90_000,
            consistency: None,
        },
    };
    let month = ProgressPointValueObject {
        slot: SlotEnum::Month,
        ..point.clone()
    };

    assert_ne!(point, month);
}
