use super::{AddLineResponse, AddedLineValueObject};
use crate::lib_test::{ladder_line, spot};
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn the_share_and_the_end_are_left_out_until_there_is_one() {
    let b = spot(PracticeKindEnum::Letters, "b");
    let answer = |last_right: Option<u32>| {
        let line = ladder_line(&b, LadderStepEnum::Keys, "bnbn");
        let done = last_right.is_some();
        let added = AddedLineValueObject {
            line,
            last_right,
            done,
        };
        serde_json::to_value(AddLineResponse::from(&added)).unwrap()
    };

    assert_eq!(answer(Some(97_222))["last_right"], 97_222);
    assert_eq!(answer(Some(97_222))["done"], true);
    assert_eq!(answer(None).get("last_right"), None);
    assert_eq!(answer(None).get("done"), None);
    assert_eq!(answer(None)["line"]["name"], "b");
}
