use std::sync::{Arc, Mutex};

use super::{ShowLessonsUseCase, TestHistoryAggregateRoot};
use crate::core::domain::lesson::lesson_state_enum::LessonStateEnum;
use crate::lib_test::{WHOLE, catalogue, facts_of, presses, start_by_steps};
use crate::{LadderStepEnum, LayoutEnum, PracticeKindEnum};

#[test]
fn a_finished_practice_shows_in_its_course() {
    let history = Arc::new(Mutex::new(TestHistoryAggregateRoot::default()));
    let show = ShowLessonsUseCase::new(Arc::new(catalogue(&["best"])), Arc::clone(&history));
    let state_of_b = || {
        let courses = show.execute(LayoutEnum::Qwerty);
        assert_eq!(courses[0].kind, PracticeKindEnum::Letters);
        let mut lessons = courses[0].parts.iter().flat_map(|part| &part.lessons);
        lessons.find(|lesson| lesson.name == "b").unwrap().state
    };
    assert_eq!(state_of_b(), LessonStateEnum::New);

    let line = "bnbn nbnb ";
    let start = start_by_steps(&[line.trim_end()]);
    for fact in facts_of(1, &start, presses(line, line, 1), WHOLE) {
        history.lock().unwrap().apply(fact);
    }

    let begun = LessonStateEnum::Begun(LadderStepEnum::Combinations);
    assert_eq!(state_of_b(), begun);
}

#[test]
fn the_rows_are_those_of_the_asked_layout() {
    let show = ShowLessonsUseCase::new(Arc::new(catalogue(&["best"])), Arc::default());
    let home_row = |layout| {
        let letters = show.execute(layout).remove(0);
        let lessons = letters.parts[0].lessons.iter();
        lessons.map(|one| one.name.clone()).collect::<Vec<_>>()
    };

    assert_eq!(home_row(LayoutEnum::Qwerty), ["s"]);
    assert_eq!(home_row(LayoutEnum::Dvorak), ["e", "t", "s", "home-row"]);
}
