use super::{AddLineResponse, AddedLineValueObject};
use crate::lib_test::{ladder_line, spot};
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn the_share_is_left_out_while_no_line_is_finished() {
    let b = spot(PracticeKindEnum::Letters, "b");
    let answer = |last_right| {
        let line = ladder_line(&b, LadderStepEnum::Keys, "bnbn");
        let added = AddedLineValueObject { line, last_right };
        serde_json::to_value(AddLineResponse::from(&added)).unwrap()
    };

    assert_eq!(answer(Some(97_222))["last_right"], 97_222);
    assert_eq!(answer(None).get("last_right"), None);
    assert_eq!(answer(None)["line"]["name"], "b");
}
