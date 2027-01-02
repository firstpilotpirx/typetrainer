use super::{
    LadderStartValueObject, LayoutEnum, LessonProgressValueObject, LessonStateEnum,
    PracticeKindEnum, SpotKeyValueObject, TrainedMistakeValueObject,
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
    let spots = letters.iter();
    let spots = spots.map(|name| spot(PracticeKindEnum::Letters, name));
    end_in(progress, None, lesson, &spots.collect::<Vec<_>>(), reached);
}

/// Ends a practice of these items in a layout.
fn end_in(
    progress: &mut LessonProgressValueObject,
    layout: Option<LayoutEnum>,
    lesson: Option<LessonMarkValueObject>,
    spots: &[SpotKeyValueObject],
    reached: Reached<'_>,
) {
    let start = LadderStartValueObject {
        spots: spots.to_vec(),
        lines: Vec::new(),
        lesson,
        layout,
    };
    let named = |name: &str| spots.iter().find(|spot| spot.name == name);
    let trained = reached.iter().map(|&(name, step, passed)| {
        let (first_right, last_right) = SHARES;
        let spot = named(name).unwrap().clone();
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
    state_in(progress, LayoutEnum::Qwerty, name)
}

fn state_in(
    progress: &LessonProgressValueObject,
    layout: LayoutEnum,
    name: &str,
) -> LessonStateEnum {
    progress.state_of(&spot(PracticeKindEnum::Letters, name), layout)
}

/// The course of the letters of "river" after this progress.
fn letters(
    progress: &LessonProgressValueObject,
    totals: &WeakSpotTotalsValueObject,
) -> LessonCourseValueObject {
    let course = LessonCatalogueDomainService::courses(&catalogue(&["river"]), <_>::default());
    let course = course.into_iter().next().unwrap();
    progress.shown(course, LayoutEnum::Qwerty, totals)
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

#[test]
fn a_letter_is_passed_and_begun_in_its_layout_only() {
    let mut progress = LessonProgressValueObject::default();
    let spots = ["t", "b"].map(|name| spot(PracticeKindEnum::Letters, name));
    let reached: Reached<'_> = &[("t", MIXED, true), ("b", WORDS, false)];

    end_in(
        &mut progress,
        Some(LayoutEnum::Colemak),
        Some(lesson(None)),
        &spots,
        reached,
    );

    let both = |layout| ["t", "b"].map(|name| state_in(&progress, layout, name));
    let reached = [LessonStateEnum::Passed, LessonStateEnum::Begun(WORDS)];
    assert_eq!(both(LayoutEnum::Colemak), reached);
    for other in [
        LayoutEnum::Qwerty,
        LayoutEnum::ColemakDh,
        LayoutEnum::Dvorak,
    ] {
        assert_eq!(both(other), [LessonStateEnum::New; 2]);
    }
}

#[test]
fn a_letter_typed_before_layouts_were_kept_counts_for_qwerty() {
    let mut progress = LessonProgressValueObject::default();

    end(
        &mut progress,
        Some(lesson(None)),
        &["f"],
        &[("f", MIXED, true)],
    );

    let states = [LayoutEnum::Qwerty, LayoutEnum::Dvorak];
    let states = states.map(|layout| state_in(&progress, layout, "f"));
    assert_eq!(states, [LessonStateEnum::Passed, LessonStateEnum::New]);
}

#[test]
fn practice_of_several_kinds_keeps_only_its_letters_by_layout() {
    let mut progress = LessonProgressValueObject::default();
    let b = spot(PracticeKindEnum::Letters, "b");
    let th = spot(PracticeKindEnum::Combinations, "th");

    end_in(
        &mut progress,
        Some(LayoutEnum::Dvorak),
        None,
        &[b.clone(), th.clone()],
        &[("b", MIXED, true), ("th", MIXED, true)],
    );

    let states = |layout| [&b, &th].map(|spot| progress.state_of(spot, layout));
    let (new, passed) = (LessonStateEnum::New, LessonStateEnum::Passed);
    assert_eq!(states(LayoutEnum::Dvorak), [passed, passed]);
    assert_eq!(states(LayoutEnum::Qwerty), [new, passed]);
}

/// The names of the passed mixes of a course in a layout.
fn passed_mixes(
    progress: &LessonProgressValueObject,
    kind: PracticeKindEnum,
    layout: LayoutEnum,
) -> Vec<String> {
    let courses = LessonCatalogueDomainService::courses(&catalogue(&["river"]), layout);
    let mut courses = courses.into_iter();
    let course = courses.find(|course| course.kind == kind).unwrap();
    let shown = progress.shown(course, layout, &WeakSpotTotalsValueObject::default());
    let lessons = shown.parts.into_iter().flat_map(|part| part.lessons);
    let passed = lessons.filter(|one| one.mix && one.state.is_passed());
    passed.map(|one| one.name).collect()
}

#[test]
fn only_a_mix_of_letters_is_passed_in_its_layout_only() {
    let mut progress = LessonProgressValueObject::default();
    let (letters, numbers) = (PracticeKindEnum::Letters, PracticeKindEnum::Numbers);
    for (kind, name) in [(letters, "r"), (numbers, "7")] {
        end_in(
            &mut progress,
            Some(LayoutEnum::Colemak),
            Some(lesson(Some("right-hand"))),
            &[spot(kind, name)],
            &[(name, MIXED, true)],
        );
    }

    let passed = |kind, layout| passed_mixes(&progress, kind, layout);
    assert_eq!(passed(letters, LayoutEnum::Colemak), ["right-hand"]);
    assert_eq!(passed(letters, LayoutEnum::Qwerty), Vec::<String>::new());
    for layout in [LayoutEnum::Colemak, LayoutEnum::Qwerty] {
        assert_eq!(passed(numbers, layout), ["right-hand"]);
    }
}

#[test]
fn a_weak_letter_is_to_be_repeated_only_where_it_is_passed() {
    let history = with_a_weak_r();
    let mut progress = LessonProgressValueObject::default();
    let r = spot(PracticeKindEnum::Letters, "r");
    let reached: Reached<'_> = &[("r", MIXED, true)];
    end_in(
        &mut progress,
        Some(LayoutEnum::Colemak),
        None,
        &[r],
        reached,
    );

    let state = |layout| {
        let courses = LessonCatalogueDomainService::courses(&catalogue(&["river"]), layout);
        let course = courses.into_iter().next().unwrap();
        let shown = progress.shown(course, layout, history.spots());
        let mut lessons = shown.parts.into_iter().flat_map(|part| part.lessons);
        lessons.find(|one| one.name == "r").unwrap().state
    };
    assert_eq!(state(LayoutEnum::Colemak), LessonStateEnum::Repeat);
    assert_eq!(state(LayoutEnum::Qwerty), LessonStateEnum::New);
}
