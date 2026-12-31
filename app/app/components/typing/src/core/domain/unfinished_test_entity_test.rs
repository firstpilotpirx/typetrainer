use super::{JournalRecordEnum, UnfinishedTestEntity};
use crate::lib_test::{WHOLE, ladder_line, press, presses, spot, start, start_by_steps};
use crate::{LadderStepEnum, PracticeKindEnum, TestIdValueObject};

#[test]
fn a_key_is_added_once() {
    let mut test = UnfinishedTestEntity::new(start("their"));
    assert_eq!(test.last_seq(), None);

    for seq in [0, 1, 1, 0] {
        test.add(press(seq));
    }

    assert_eq!(test.last_seq(), Some(1));
    assert_eq!(test.keys(), [press(0), press(1)]);
    assert_eq!(test.start(), &start("their"));
    assert_eq!(test.result(WHOLE).speed, 400);
}

#[test]
fn practice_by_steps_grows_and_tells_how_far_it_came() {
    let mut practice = UnfinishedTestEntity::new(start_by_steps(&["bnbn"]));
    let b = spot(PracticeKindEnum::Letters, "b");
    practice.take(JournalRecordEnum::LineAdded {
        test: TestIdValueObject::from_numbers(0, 1),
        line: ladder_line(&b, LadderStepEnum::Combinations, "ab"),
    });
    for key in presses("bnbn ab ", "bnbn ab ", 1) {
        practice.add(key);
    }

    let trained = practice.result(WHOLE).trained.unwrap();

    assert_eq!(practice.start().words.words(), ["bnbn", "ab"]);
    let steps = trained.iter().map(|mistake| (&mistake.spot, mistake.step));
    let steps: Vec<_> = steps.collect();
    assert_eq!(steps, [(&b, LadderStepEnum::Words)]);
}

#[test]
fn a_test_trains_no_mistakes() {
    let test = UnfinishedTestEntity::new(start("their"));

    assert_eq!(test.result(WHOLE).trained, None);
}
