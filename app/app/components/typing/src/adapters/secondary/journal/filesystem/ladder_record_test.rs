use super::{LadderStartRecord, LadderStartValueObject, LadderStepEnum};
use crate::PracticeKindEnum;
use crate::lib_test::{ladder_line, spot};

#[test]
fn every_step_comes_back_from_its_record() {
    let seven = spot(PracticeKindEnum::Numbers, "7");
    let steps = [
        LadderStepEnum::Keys,
        LadderStepEnum::Combinations,
        LadderStepEnum::Words,
        LadderStepEnum::Mixed,
    ];
    let start = LadderStartValueObject {
        spots: vec![seven.clone()],
        lines: steps.map(|step| ladder_line(&seven, step, "71")).to_vec(),
        lesson: None,
    };

    let text = serde_json::to_string(&LadderStartRecord::from(&start)).unwrap();

    let line = |step| format!(r#"{{"what":"numbers","name":"7","step":"{step}","words":["71"]}}"#);
    let lines = ["keys", "combinations", "words", "mixed"].map(line);
    let lines = lines.join(",");
    assert_eq!(
        text,
        format!(r#"{{"spots":[{{"what":"numbers","name":"7"}}],"lines":[{lines}]}}"#)
    );
    let read: LadderStartRecord = serde_json::from_str(&text).unwrap();
    assert_eq!(LadderStartValueObject::from(read), start);
}
