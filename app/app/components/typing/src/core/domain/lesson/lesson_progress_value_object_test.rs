use super::{
    LadderStartValueObject, LessonProgressValueObject, LessonStateEnum, PracticeKindEnum,
    TrainedMistakeValueObject,
};
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;
use crate::core::domain::lesson::lesson_catalogue_domain_service::LessonCatalogueDomainService;
use crate::core::domain::lesson::lesson_course_value_object::LessonCourseValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;
use crate::lib_test::{catalogue, spot, with_a_weak_r};

const WORDS: LadderStepEnum = LadderStepEnum::Words;
const MIXED: LadderStepEnum = LadderStepEnum::Mixed;
const KEYS: LadderStepEnum = LadderStepEnum::Keys;

/// How much was right in the first and in the last line.
const SHARES: (u32, u32) = (90_000, 97_000);

/// How far the letters of one practice came, and whether each passed.
type Reached<'a> = &'a [(&'a str, LadderStepEnum, bool)];

/// Ends a practice of letters, with the mark of a lesson or without.
fn end(
    progress: &mut LessonProgressValueObject,
    lesson: Option<LessonMarkValueObject>,
    letters: &[&str],
    reached: Reached<'_>,
) {
    let letter = |name: &str| spot(PracticeKindEnum::Letters, name);
    let start = LadderStartValueObject {
        spots: letters.iter().map(|name| letter(name)).collect(),
        lines: Vec::new(),
        lesson,
        layout: None,
    };
    let trained = reached.iter().map(|&(name, step, passed)| {
        let (first_right, last_right) = SHARES;
        let spot = letter(name);
        TrainedMistakeValueObject {
            spot,
            first_right,
            last_right,
            step,
            passed,
        }
    });
    progress.add(&start, &trained.collect::<Vec<_>>());
}

fn lesson(mix: Option<&str>) -> LessonMarkValueObject {
    LessonMarkValueObject {
        capitals: false,
        mix: mix.map(str::to_owned),
    }
}

fn state(progress: &LessonProgressValueObject, name: &str) -> LessonStateEnum {
    progress.state_of(&spot(PracticeKindEnum::Letters, name))
}

/// The course of the letters of "river" after this progress.
fn letters(
    progress: &LessonProgressValueObject,
    totals: &WeakSpotTotalsValueObject,
) -> LessonCourseValueObject {
    let course = LessonCatalogueDomainService::courses(&catalogue(&["river"]), <_>::default());
    let course = course.into_iter().next().unwrap();
    progress.shown(course, totals)
}

#[test]
fn a_passed_lesson_typed_again_badly_stays_passed() {
    let mut progress = LessonProgressValueObject::default();
    assert_eq!(state(&progress, "b"), LessonStateEnum::New);
    end(
        &mut progress,
        Some(lesson(None)),
        &["b"],
        &[("b", MIXED, true)],
    );

    end(
        &mut progress,
        Some(lesson(None)),
        &["b"],
        &[("b", KEYS, false)],
    );

    assert_eq!(state(&progress, "b"), LessonStateEnum::Passed);
}

#[test]
fn a_begun_lesson_shows_the_last_step_reached() {
    let mut progress = LessonProgressValueObject::default();
    end(
        &mut progress,
        Some(lesson(None)),
        &["a"],
        &[("a", MIXED, false)],
    );

    end(&mut progress, None, &["a"], &[("a", WORDS, false)]);
    end(&mut progress, Some(lesson(None)), &["a"], &[]);

    assert_eq!(state(&progress, "a"), LessonStateEnum::Begun(WORDS));
}

#[test]
fn one_of_two_passed() {
    let mut progress = LessonProgressValueObject::default();

    let reached: Reached<'_> = &[("r", MIXED, true), ("b", WORDS, false)];
    end(&mut progress, Some(lesson(None)), &["r", "b"], reached);

    assert_eq!(state(&progress, "r"), LessonStateEnum::Passed);
    assert_eq!(state(&progress, "b"), LessonStateEnum::Begun(WORDS));
}

#[test]
fn practice_of_mistakes_passes_a_lesson_too() {
    let mut progress = LessonProgressValueObject::default();

    end(&mut progress, None, &["b"], &[("b", MIXED, true)]);

    assert_eq!(state(&progress, "b"), LessonStateEnum::Passed);
}

#[test]
fn a_mix_is_passed_when_every_item_passed_in_one_go() {
    let mut progress = LessonProgressValueObject::default();
    let totals = WeakSpotTotalsValueObject::default();
    let states = |progress: &LessonProgressValueObject| {
        let course = letters(progress, &totals);
        let top = course.parts[0].lessons.iter();
        top.map(|one| (one.name.clone(), one.state))
            .collect::<Vec<_>>()
    };
    let new = |name: &str| (name.to_owned(), LessonStateEnum::New);
    let names = ["r", "e", "i"];
    let reached: Reached<'_> = &[("r", MIXED, true), ("e", MIXED, true)];
    end(
        &mut progress,
        Some(lesson(Some("top-row"))),
        &names,
        reached,
    );
    let reached: Reached<'_> = &[("i", MIXED, true)];
    end(
        &mut progress,
        Some(lesson(Some("top-row"))),
        &names,
        reached,
    );
    assert_eq!(states(&progress), ["r", "e", "i", "top-row"].map(new));

    let all = names.map(|name| (name, MIXED, true));
    end(&mut progress, Some(lesson(Some("top-row"))), &names, &all);

    let passed = ("top-row".to_owned(), LessonStateEnum::Passed);
    assert_eq!(states(&progress), [new("r"), new("e"), new("i"), passed]);
}

#[test]
fn a_passed_lesson_that_goes_wrong_again_is_to_be_repeated() {
    let history = with_a_weak_r();
    let mut progress = LessonProgressValueObject::default();
    let of_r = |progress: &LessonProgressValueObject| {
        let course = letters(progress, history.spots());
        (course.parts[0].lessons[0].state, course.passed())
    };
    assert_eq!(of_r(&progress), (LessonStateEnum::New, 0));

    end(
        &mut progress,
        Some(lesson(None)),
        &["r"],
        &[("r", MIXED, true)],
    );

    assert_eq!(of_r(&progress), (LessonStateEnum::Repeat, 1));
}
