use super::{
    LadderStartValueObject, LayoutEnum, LessonChoiceEnum, LessonStartDomainService, PracticeError,
    PracticeKindEnum, RandomOrderDomainService,
};
use crate::core::domain::ladder::ladder_course_value_object::LadderCourseValueObject;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::ladder::ladder_text_domain_service::LadderTextDomainService;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;
use crate::lib_test::catalogue;

const HOME: [&str; 8] = [
    "ask", "jag", "flash", "had", "glad", "fall", "their", "problem",
];
const LONG: [&str; 10] = [
    "improbable",
    "possibly",
    "children",
    "language",
    "question",
    "together",
    "business",
    "anything",
    "tea",
    "river",
];

fn mix(name: &str) -> LessonChoiceEnum {
    LessonChoiceEnum::Mix(name.to_owned())
}

fn items(names: &[&str]) -> LessonChoiceEnum {
    LessonChoiceEnum::Items(names.iter().map(|&name| name.to_owned()).collect())
}

fn start_of(
    list: &[&str],
    kind: PracticeKindEnum,
    choice: LessonChoiceEnum,
    seed: u64,
) -> Result<LadderStartValueObject, PracticeError> {
    start_in(LayoutEnum::Qwerty, list, kind, choice, seed)
}

fn start_in(
    layout: LayoutEnum,
    list: &[&str],
    kind: PracticeKindEnum,
    choice: LessonChoiceEnum,
    seed: u64,
) -> Result<LadderStartValueObject, PracticeError> {
    let mut order = RandomOrderDomainService::new(seed);
    LessonStartDomainService::new(&catalogue(list), layout).start(kind, choice, false, &mut order)
}

fn names(start: &LadderStartValueObject) -> Vec<&str> {
    start.spots.iter().map(|spot| spot.name.as_str()).collect()
}

/// The lines of a start, one for each of its items.
fn with_lines(list: &[&str], mut start: LadderStartValueObject) -> LadderStartValueObject {
    let (catalogue, totals) = (catalogue(list), WeakSpotTotalsValueObject::default());
    let mut order = RandomOrderDomainService::new(1);
    for _ in 0..start.spots.len() {
        let length = TestLengthValueObject::of_lesson();
        let course = LadderCourseValueObject::after(&start, &[], length);
        let lesson = start.lesson.as_ref();
        let text = LadderTextDomainService::new(&catalogue, &totals, lesson, start.layout);
        let line = text.next(&course, &mut order);
        start.lines.extend(line);
    }
    start
}

#[test]
fn a_lesson_of_a_letter_begins_with_keys() {
    let start = start_of(&HOME, PracticeKindEnum::Letters, items(&["b"]), 1).unwrap();
    assert_eq!(start.lesson.as_ref().unwrap().mix, None);

    let start = with_lines(&HOME, start);

    let line = &start.lines[0];
    assert_eq!(
        (line.spot.name.as_str(), line.step),
        ("b", LadderStepEnum::Keys)
    );
    assert!(line.words.iter().all(|group| group.contains('b')));
    assert!(
        line.words
            .iter()
            .all(|group| !group.replace('b', "").is_empty())
    );
}

#[test]
fn mix_of_the_home_row() {
    let start = start_of(&HOME, PracticeKindEnum::Letters, mix("home-row"), 1).unwrap();

    let start = with_lines(&HOME, start);

    let trained = start.lines.iter().map(|line| line.spot.name.as_str());
    assert_eq!(trained.collect::<String>(), "fjdksalgh");
    for line in &start.lines {
        assert_eq!(line.step, LadderStepEnum::Mixed);
        let text = line.words.concat();
        assert!(
            text.chars().all(|letter| "asdfghjkl".contains(letter)),
            "{text}"
        );
    }
}

#[test]
fn mix_of_the_home_row_of_colemak() {
    let list = ["stone", "rain", "aside", "hand", "their", "problem"];
    let letters = PracticeKindEnum::Letters;
    let start = start_in(LayoutEnum::Colemak, &list, letters, mix("home-row"), 1).unwrap();

    let start = with_lines(&list, start);

    let trained = start.lines.iter().map(|line| line.spot.name.as_str());
    assert_eq!(trained.collect::<String>(), "tnseraiodh");
    for line in &start.lines {
        let text = line.words.concat();
        assert!(
            text.chars().all(|letter| "arstdhneio".contains(letter)),
            "{text}"
        );
    }
}

#[test]
fn only_a_lesson_of_letters_keeps_the_layout() {
    let layout_of = |kind, name| {
        let start = start_in(LayoutEnum::Dvorak, &HOME, kind, items(&[name]), 1);
        start.unwrap().layout
    };

    let of_a_letter = layout_of(PracticeKindEnum::Letters, "b");
    assert_eq!(of_a_letter, Some(LayoutEnum::Dvorak));
    assert_eq!(layout_of(PracticeKindEnum::Combinations, "th"), None);
    assert_eq!(layout_of(PracticeKindEnum::Numbers, "7"), None);
}

#[test]
fn a_lesson_of_long_words_takes_six_new_ones_every_time() {
    let long = |seed| start_of(&LONG, PracticeKindEnum::Words, mix("long"), seed).unwrap();
    let first = long(1);

    let start = with_lines(&LONG, first.clone());

    assert_eq!(start.spots.len(), 6);
    assert_ne!(names(&first), names(&long(2)));
    for line in &start.lines {
        assert_eq!(line.step, LadderStepEnum::Mixed);
        assert!(line.words.iter().all(|word| word.len() >= 8));
        assert_eq!(line.words[0], line.spot.name);
    }
    let medium = start_of(&LONG, PracticeKindEnum::Words, mix("medium"), 1).unwrap();
    assert_eq!(names(&medium), ["river"]);
}

#[test]
fn what_cannot_be_trained_is_refused() {
    let refused = |kind, choice| start_of(&["tea", "jam"], kind, choice, 1).unwrap_err();
    let unknown = |group: &str| PracticeError::UnknownGroup {
        group: group.to_owned(),
    };

    let letters = PracticeKindEnum::Letters;
    assert_eq!(refused(letters, items(&[])), PracticeError::NoSpot);
    let item = || "b".to_owned();
    assert_eq!(
        refused(letters, items(&["b"])),
        PracticeError::NotInWords { item: item() }
    );
    let twice = PracticeError::SpotTwice {
        item: "t".to_owned(),
    };
    assert_eq!(refused(letters, items(&["t", "t"])), twice);
    assert_eq!(refused(letters, mix("row")), unknown("row"));
    assert_eq!(refused(letters, mix("bottom-row")), PracticeError::NoWord);
    let words = PracticeKindEnum::Words;
    assert_eq!(refused(words, mix("all")), unknown("all"));
    assert_eq!(refused(words, mix("long")), PracticeError::NoWord);
}

#[test]
fn only_letters_combinations_and_words_take_capitals() {
    let list = catalogue(&["tea"]);
    let wish = |kind, name| {
        let mut order = RandomOrderDomainService::new(1);
        let start = LessonStartDomainService::new(&list, LayoutEnum::Qwerty);
        start.start(kind, items(&[name]), true, &mut order)
    };

    let letter = wish(PracticeKindEnum::Letters, "t").unwrap();
    assert!(letter.lesson.unwrap().capitals);
    let digit = wish(PracticeKindEnum::Numbers, "7");
    assert_eq!(digit, Err(PracticeError::NoCapitals));
}
