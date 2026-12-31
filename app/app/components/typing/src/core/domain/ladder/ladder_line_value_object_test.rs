use super::LadderStepEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::{ladder_line, spot};

#[test]
fn a_line_names_its_mistake_and_step() {
    let of_b = spot(PracticeKindEnum::Letters, "b");

    let line = ladder_line(&of_b, LadderStepEnum::Words, "best able");

    assert_eq!((&line.spot, line.step), (&of_b, LadderStepEnum::Words));
    assert_eq!(line.words, ["best", "able"]);
}
