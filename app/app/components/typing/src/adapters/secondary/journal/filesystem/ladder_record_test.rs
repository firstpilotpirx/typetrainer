use super::{LadderStartRecord, LadderStartValueObject, LadderStepEnum, LessonMarkValueObject};
use crate::lib_test::{ladder_line, spot};
use crate::{LayoutEnum, PracticeKindEnum};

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
        layout: None,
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

#[test]
fn a_lesson_comes_back_with_its_mark() {
    let marks = [
        (None, r#"{"capitals":true}"#),
        (Some("home-row"), r#"{"capitals":true,"mix":"home-row"}"#),
    ];
    for (mix, mark) in marks {
        let start = LadderStartValueObject {
            spots: Vec::new(),
            lines: Vec::new(),
            lesson: Some(LessonMarkValueObject {
                capitals: true,
                mix: mix.map(str::to_owned),
            }),
            layout: None,
        };

        let text = serde_json::to_string(&LadderStartRecord::from(&start)).unwrap();

        let expected = format!(r#"{{"spots":[],"lines":[],"lesson":{mark}}}"#);
        assert_eq!(text, expected);
        let read: LadderStartRecord = serde_json::from_str(&text).unwrap();
        assert_eq!(LadderStartValueObject::from(read), start);
    }
    let unknown = r#"{"spots":[],"lines":[],"lesson":{"capitals":true,"more":1}}"#;
    assert!(serde_json::from_str::<LadderStartRecord>(unknown).is_err());
}

#[test]
fn the_layout_comes_back_by_its_name() {
    let layouts = [
        (LayoutEnum::Qwerty, "qwerty"),
        (LayoutEnum::Colemak, "colemak"),
        (LayoutEnum::ColemakDh, "colemak_dh"),
        (LayoutEnum::Dvorak, "dvorak"),
    ];
    for (layout, name) in layouts {
        let start = LadderStartValueObject {
            spots: vec![spot(PracticeKindEnum::Letters, "t")],
            lines: Vec::new(),
            lesson: None,
            layout: Some(layout),
        };

        let text = serde_json::to_string(&LadderStartRecord::from(&start)).unwrap();

        let spots = r#"[{"what":"letters","name":"t"}]"#;
        let expected = format!(r#"{{"spots":{spots},"lines":[],"layout":"{name}"}}"#);
        assert_eq!(text, expected);
        let read: LadderStartRecord = serde_json::from_str(&text).unwrap();
        assert_eq!(LadderStartValueObject::from(read), start);
    }
    let unknown = r#"{"spots":[],"lines":[],"layout":"workman"}"#;
    assert!(serde_json::from_str::<LadderStartRecord>(unknown).is_err());
}

#[test]
fn a_start_of_an_older_version_has_no_layout() {
    let old = r#"{"spots":[{"what":"letters","name":"f"}],"lines":[],"lesson":{"capitals":false}}"#;

    let read: LadderStartRecord = serde_json::from_str(old).unwrap();

    assert_eq!(LadderStartValueObject::from(read).layout, None);
}
