use super::{PlaceMarkEnum, ReviewedTextValueObject};
use crate::lib_test::presses;

#[test]
fn an_erased_place_leaves_the_text_and_keeps_its_slip() {
    let mut text = ReviewedTextValueObject::default();
    let keys = presses("ab", "ax⌫b", 1);
    let place = keys[1].place;

    text.fill(&keys[0]);
    text.fill(&keys[1]);
    assert!(!text.is_right(place));
    assert!(text.erase(place));
    assert!(!text.erase(place));
    assert_eq!(text.runs().len(), 1);

    text.fill(&keys[3]);
    assert!(text.is_right(place));
    let marks: Vec<PlaceMarkEnum> = text.runs().iter().map(|run| run.mark).collect();
    assert_eq!(marks, [PlaceMarkEnum::Right, PlaceMarkEnum::Corrected]);
}
