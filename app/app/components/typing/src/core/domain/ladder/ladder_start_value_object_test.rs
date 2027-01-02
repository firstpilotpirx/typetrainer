use super::{LadderStartValueObject, LayoutEnum};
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
        layout: None,
    };

    assert!(start.spots.contains(&r));
    assert!(start.lines.iter().all(|line| line.spot != r));
}

#[test]
fn only_practice_with_a_letter_has_a_layout() {
    let letter = spot(PracticeKindEnum::Letters, "b");
    let word = spot(PracticeKindEnum::Words, "best");
    let layout_of = |spots, layout| {
        let start = LadderStartValueObject {
            spots,
            lines: Vec::new(),
            lesson: None,
            layout: None,
        };
        start.in_layout(layout).layout
    };
    let colemak = Some(LayoutEnum::Colemak);

    assert_eq!(
        layout_of(vec![word.clone(), letter.clone()], colemak),
        colemak
    );
    assert_eq!(layout_of(vec![word], colemak), None);
    assert_eq!(layout_of(vec![letter], None), None);
}
