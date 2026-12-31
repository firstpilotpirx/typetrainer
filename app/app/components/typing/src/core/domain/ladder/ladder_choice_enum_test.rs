use super::{LadderChoiceEnum, LadderWishEnum};
use crate::PracticeKindEnum;
use crate::lib_test::spot;

#[test]
fn named_mistakes_are_not_the_worst_ones() {
    let b = spot(PracticeKindEnum::Letters, "b");
    let letters = LadderWishEnum::Kind(PracticeKindEnum::Letters);

    assert_ne!(
        LadderChoiceEnum::Named(vec![b]),
        LadderChoiceEnum::Worst(letters)
    );
}
