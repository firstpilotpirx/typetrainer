use std::sync::{Arc, Mutex};

use super::{
    LessonChoiceEnum, RandomService, StartLessonUseCase, StartTestError, TypingTestEntity,
};
use crate::lib_test::{Outside, catalogue};
use crate::{LadderStepEnum, LayoutEnum, LessonMarkValueObject, PracticeError, PracticeKindEnum};

fn start(choice: LessonChoiceEnum) -> Result<TypingTestEntity, StartTestError> {
    let catalogue = Arc::new(catalogue(&["river", "their", "best"]));
    let random: Arc<dyn RandomService> = Arc::new(Outside::default());
    let start = StartLessonUseCase::new(&catalogue, &Arc::new(Mutex::default()), &random);
    start.execute(PracticeKindEnum::Letters, choice, true, LayoutEnum::Colemak)
}

#[test]
fn a_lesson_of_two_letters_gives_them_lines_in_turn() {
    let items = ["r", "b"].map(str::to_owned).to_vec();

    let test = start(LessonChoiceEnum::Items(items)).unwrap();

    assert_eq!(test.length().seconds(), 3_600);
    let steps = test.steps().unwrap();
    let lines: Vec<(&str, LadderStepEnum)> = steps
        .lines
        .iter()
        .map(|line| (line.spot.name.as_str(), line.step))
        .collect();
    assert_eq!(
        lines,
        ["r", "b", "r"].map(|name| (name, LadderStepEnum::Keys))
    );
    let mark = LessonMarkValueObject {
        capitals: true,
        mix: None,
    };
    assert_eq!(steps.lesson, Some(mark));
    assert_eq!(steps.layout, Some(LayoutEnum::Colemak));
}

#[test]
fn what_cannot_be_trained_gives_no_lesson() {
    let item = "q".to_owned();
    let refused = start(LessonChoiceEnum::Items(vec![item.clone()]));

    let reason = StartTestError::Practice(PracticeError::NotInWords { item });
    assert_eq!(refused.map(|_| ()), Err(reason));
}
