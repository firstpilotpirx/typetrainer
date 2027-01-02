use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::ladder::ladder_choice_enum::LadderChoiceEnum;
use crate::lib_test::{length, press, spot, start, use_cases};
use crate::{LayoutEnum, PracticeKindEnum};

#[test]
fn a_started_practice_grows_after_its_first_key() {
    let cases = use_cases();
    let choice = LadderChoiceEnum::Named(vec![spot(PracticeKindEnum::Letters, "h")]);
    let practice = &cases.ladder.start;
    let test = practice
        .execute(length(300), choice, LayoutEnum::Qwerty)
        .unwrap();
    let keys = KeyBatchValueObject::from_keys(vec![press(0)]).unwrap();
    let begun = Some(start("other"));
    cases.record.execute(test.id(), begun, keys).unwrap();

    let held = test.steps().unwrap().lines.len();
    let added = cases.ladder.add_line.execute(test.id(), held).unwrap();

    assert_eq!(added.line.spot.name, "h");
}
