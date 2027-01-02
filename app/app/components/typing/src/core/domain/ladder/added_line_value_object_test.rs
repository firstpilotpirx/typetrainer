use super::AddedLineValueObject;
use crate::lib_test::{ladder_line, spot};
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn answers_with_another_share_differ() {
    let b = spot(PracticeKindEnum::Letters, "b");
    let answer = |last_right| AddedLineValueObject {
        line: ladder_line(&b, LadderStepEnum::Keys, "bnbn"),
        last_right,
        done: false,
    };

    assert_eq!(answer(None), answer(None));
    assert_ne!(answer(None), answer(Some(95_000)));
}
