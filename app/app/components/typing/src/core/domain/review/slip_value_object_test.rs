use super::SlipValueObject;
use crate::lib_test::presses;

#[test]
fn a_slip_is_open_until_it_is_closed_for_the_first_time() {
    let keys = presses("abc", "xy", 1);
    let mut slip = SlipValueObject::begin(&keys[0], 4);
    slip.collect(&keys[1]);
    assert!(slip.is_open() && !slip.covers(4));

    slip.close(6);
    slip.close(9);

    assert!(!slip.is_open());
    let covered = [3, 4, 5, 6].map(|number| slip.covers(number));
    assert_eq!(covered, [false, true, true, false]);
    assert_eq!((slip.needed.as_str(), slip.typed.as_str()), ("ab", "xy"));
}
