use super::LadderStartValueObject;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::{ladder_line, spot};

#[test]
fn a_picked_mistake_needs_no_line() {
    let [b, r] = ["b", "r"].map(|name| spot(PracticeKindEnum::Letters, name));

    let start = LadderStartValueObject {
        lines: vec![ladder_line(&b, LadderStepEnum::Keys, "bnbn")],
        spots: vec![b, r.clone()],
        lesson: None,
    };

    assert!(start.spots.contains(&r));
    assert!(start.lines.iter().all(|line| line.spot != r));
}
