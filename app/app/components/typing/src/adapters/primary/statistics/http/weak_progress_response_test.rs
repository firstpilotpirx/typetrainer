use super::{WeakProgressResponse, WeakProgressValueObject};
use crate::core::domain::weakprogress::weak_kind_value_object::WeakKindValueObject;

#[test]
fn every_kind_keeps_its_place() {
    let kind = |weak| WeakKindValueObject {
        weak,
        ..<_>::default()
    };
    let told = WeakProgressResponse::from(WeakProgressValueObject {
        letters: kind(1),
        combinations: kind(2),
        words: kind(3),
    });

    let weak = [told.letters, told.combinations, told.words].map(|kind| kind.weak);
    assert_eq!(weak, [1, 2, 3]);
}
