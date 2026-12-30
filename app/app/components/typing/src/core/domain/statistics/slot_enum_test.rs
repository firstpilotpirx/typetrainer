use jiff::civil::{Date, date};

use super::SlotEnum;

/// A Thursday.
const FIRST: Date = date(2026, 1, 15);

#[test]
fn all_time_of_a_new_user_has_a_point_for_each_day() {
    let slot = |last| SlotEnum::shortest_for(FIRST, last);

    assert_eq!(slot(FIRST), SlotEnum::Day);
    assert_eq!(slot(date(2026, 1, 24)), SlotEnum::Day);
    assert_eq!(slot(date(2026, 1, 29)), SlotEnum::Day);
}

#[test]
fn a_longer_history_has_longer_slots() {
    let slot = |last| SlotEnum::shortest_for(FIRST, last);

    assert_eq!(slot(date(2026, 1, 30)), SlotEnum::Week);
    // WHY: the 15th week from Monday 12 January on ends on Sunday 26 April.
    assert_eq!(slot(date(2026, 4, 26)), SlotEnum::Week);
    assert_eq!(slot(date(2026, 4, 27)), SlotEnum::Month);
    assert_eq!(slot(date(2027, 3, 31)), SlotEnum::Month);
    assert_eq!(slot(date(2027, 4, 1)), SlotEnum::Quarter);
    assert_eq!(slot(date(2029, 9, 30)), SlotEnum::Quarter);
    assert_eq!(slot(date(2029, 10, 1)), SlotEnum::Year);
    assert_eq!(slot(date(2050, 1, 1)), SlotEnum::Year);
}

#[test]
fn a_slot_begins_on_its_first_day() {
    let start = |slot: SlotEnum, day| slot.start(day, FIRST);
    let day = date(2026, 5, 20);

    assert_eq!(start(SlotEnum::Test, day), day);
    assert_eq!(start(SlotEnum::Day, day), day);
    assert_eq!(start(SlotEnum::TwoDays, FIRST), FIRST);
    assert_eq!(start(SlotEnum::TwoDays, date(2026, 1, 16)), FIRST);
    assert_eq!(
        start(SlotEnum::TwoDays, date(2026, 1, 17)),
        date(2026, 1, 17)
    );
    assert_eq!(start(SlotEnum::Week, day), date(2026, 5, 18));
    assert_eq!(start(SlotEnum::Month, day), date(2026, 5, 1));
    assert_eq!(start(SlotEnum::Quarter, day), date(2026, 4, 1));
    assert_eq!(
        start(SlotEnum::Quarter, date(2026, 12, 31)),
        date(2026, 10, 1)
    );
    assert_eq!(start(SlotEnum::Year, day), date(2026, 1, 1));
}
