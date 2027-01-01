use super::{SlipValueObject, SlipsValueObject};
use crate::lib_test::press;

/// Mistakes that began at these places of one word.
fn slips(places: &[u32]) -> SlipsValueObject {
    let mut slips = SlipsValueObject::default();
    for (number, &place) in places.iter().enumerate() {
        slips.begin(SlipValueObject::begin(&press(place), number));
    }
    slips
}

fn erased(slips: &mut SlipsValueObject, places: &[u32]) -> Vec<u32> {
    for &place in places {
        slips.erase(press(place).place);
    }
    slips.end_run();
    slips.all().iter().map(|slip| slip.erased).collect()
}

#[test]
fn an_erased_place_belongs_to_the_last_mistake_before_it() {
    assert_eq!(erased(&mut slips(&[1, 3]), &[4, 3, 2, 1]), [2, 2]);
    assert_eq!(erased(&mut slips(&[1, 1]), &[1]), [0, 1]);
}

#[test]
fn a_run_that_does_not_reach_a_mistake_belongs_to_none() {
    let mut early = slips(&[1]);

    assert_eq!(erased(&mut early, &[4, 3]), [0]);
    assert_eq!(early.erased(), 2);
}

#[test]
fn a_closed_mistake_takes_no_more_erased_letters() {
    let mut closed = slips(&[1, 3]);
    closed.close(press(3).place, 9);

    assert_eq!(erased(&mut closed, &[3, 2, 1]), [3, 0]);
}
