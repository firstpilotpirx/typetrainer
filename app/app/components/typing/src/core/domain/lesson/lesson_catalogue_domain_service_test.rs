use super::{LayoutEnum, LessonCatalogueDomainService, LessonCourseValueObject, PracticeKindEnum};
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::ladder::ladder_text_domain_service::LadderTextDomainService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::{KINDS, catalogue, spot};

const WORD_LIST: &str = include_str!("../../../../words/words.txt");

/// The first combinations of each part in the order of the course.
const FIRST: [&str; 4] = [
    "th he in an er re on at nd ou to en",
    "the and ing ion for you hat ent tha her thi tio",
    "tion that with ther this atio have thin here ment from ould",
    "ation thing other about there tions their ction which would eople peopl",
];

fn courses(words: &[&str]) -> Vec<LessonCourseValueObject> {
    LessonCatalogueDomainService::courses(&catalogue(words), LayoutEnum::Qwerty)
}

fn course(words: &[&str], kind: PracticeKindEnum) -> LessonCourseValueObject {
    let mut courses = courses(words).into_iter();
    courses.find(|course| course.kind == kind).unwrap()
}

/// Every part with its lessons, the mixes in brackets.
fn shown(course: &LessonCourseValueObject) -> Vec<String> {
    let parts = course.parts.iter().map(|part| {
        let lessons = part.lessons.iter().map(|lesson| {
            if lesson.mix {
                format!("[{}]", lesson.name)
            } else {
                lesson.name.clone()
            }
        });
        let lessons: Vec<String> = lessons.collect();
        format!("{}: {}", part.id, lessons.join(" "))
    });
    parts.collect()
}

fn built_in_list() -> WordListValueObject {
    let entries = WORD_LIST.lines().map(|line| {
        let (word, frequency) = line.split_once('\t').unwrap();
        (word, frequency.parse().unwrap())
    });
    WordListValueObject::from_frequencies(entries).unwrap()
}

fn built_in() -> Vec<LessonCourseValueObject> {
    built_in_for(LayoutEnum::Qwerty)
}

fn built_in_for(layout: LayoutEnum) -> Vec<LessonCourseValueObject> {
    LessonCatalogueDomainService::courses(
        &PracticeCatalogueValueObject::from_list(&built_in_list()),
        layout,
    )
}

#[test]
fn the_built_in_list_has_a_lesson_for_everything() {
    let courses = built_in();

    let kinds: Vec<_> = courses.iter().map(|course| course.kind).collect();
    let totals: Vec<_> = courses.iter().map(LessonCourseValueObject::total).collect();
    assert_eq!(kinds, KINDS.map(|(_, kind)| kind));
    assert_eq!(totals, [32, 196, 3, 13, 36]);
}

#[test]
fn course_of_letters() {
    assert_eq!(
        shown(&built_in()[0]),
        [
            "home-row: f j d k s a l g h [home-row]",
            "top-row: r u e i w o t y q p [top-row]",
            "bottom-row: v m c n b x z [bottom-row]",
            "together: [left-hand] [right-hand] [all]",
        ]
    );
}

#[test]
fn course_of_letters_by_layout() {
    for (layout, rows) in [
        (
            LayoutEnum::Colemak,
            ["t n s e r a i o d h", "p l f u w y g j q", "v m c k b x z"],
        ),
        (
            LayoutEnum::ColemakDh,
            ["t n s e r a i o g m", "p l f u w y b j q", "d h c k v x z"],
        ),
        (
            LayoutEnum::Dvorak,
            ["u h e t o a n s i d", "p g c r y f l", "k m j b x q w v z"],
        ),
    ] {
        let courses = built_in_for(layout);

        let [home, top, bottom] = rows;
        let expected = [
            format!("home-row: {home} [home-row]"),
            format!("top-row: {top} [top-row]"),
            format!("bottom-row: {bottom} [bottom-row]"),
            "together: [left-hand] [right-hand] [all]".to_owned(),
        ];
        assert_eq!(shown(&courses[0]), expected, "{layout:?}");
        assert_eq!(courses[1..], built_in()[1..], "{layout:?}");
    }
}

#[test]
fn the_hands_of_dvorak() {
    let letters = built_in_for(LayoutEnum::Dvorak).remove(0);

    let hand = |id| {
        let mut letters = letters.mix(id).unwrap().items.clone();
        letters.sort_unstable();
        letters.concat()
    };

    assert_eq!(hand("left-hand"), "aeijkopquxy");
    assert_eq!(hand("right-hand"), "bcdfghlmnrstvwz");
}

#[test]
fn course_of_combinations() {
    let course = &built_in()[1];

    let parts = course.parts.iter().map(|part| {
        let single = part.lessons.iter().filter(|one| !one.mix).count();
        (part.id.as_str(), single, part.lessons.len())
    });
    let parts: Vec<_> = parts.collect();
    assert_eq!(
        parts,
        [("2", 48, 49), ("3", 48, 49), ("4", 48, 49), ("5", 48, 49)]
    );
    for ((part, first), (size, ..)) in shown(course).iter().zip(FIRST).zip(parts) {
        assert!(part.starts_with(&format!("{size}: {first} ")), "{part}");
        assert!(part.ends_with(&format!(" [{size}]")), "{part}");
    }
}

#[test]
fn courses_of_words_numbers_and_symbols() {
    let courses = built_in();

    assert_eq!(shown(&courses[2]), ["words: [short] [medium] [long]"]);
    assert_eq!(
        shown(&courses[3]),
        ["numbers: 1 2 3 4 5 6 7 8 9 0 [left-hand] [right-hand] [all]"]
    );
    let symbols = shown(&courses[4]);
    assert_eq!(symbols[1], "brackets: ( ) [ ] { } < > [brackets]");
    assert_eq!(symbols[3], "together: [all]");
    assert_eq!(symbols.len(), 4);
}

#[test]
fn a_letter_in_no_word_has_no_lesson() {
    let letters = course(&["rush", "jam"], PracticeKindEnum::Letters);

    assert_eq!(
        shown(&letters),
        [
            "home-row: j s a h [home-row]",
            "top-row: r u [top-row]",
            "bottom-row: m",
            "together: [left-hand] [right-hand] [all]",
        ]
    );
    assert_eq!(letters.mix("left-hand").unwrap().items, ["s", "a", "r"]);
}

#[test]
fn a_list_without_long_words_has_no_lesson_of_them() {
    let list = ["tea", "river"];

    let words = course(&list, PracticeKindEnum::Words);

    assert_eq!(shown(&words), ["words: [short] [medium]"]);
}

#[test]
fn a_part_without_a_lesson_is_left_out() {
    let combinations = course(&["tea"], PracticeKindEnum::Combinations);

    assert_eq!(shown(&combinations), ["2: ea te [2]", "3: tea"]);
}

#[test]
fn every_offered_combination_of_the_built_in_list_has_words_for_every_step() {
    let list = built_in_list();
    let catalogue = PracticeCatalogueValueObject::from_list(&list);
    let totals = WeakSpotTotalsValueObject::new(&list);
    let text = LadderTextDomainService::new(&catalogue, &totals, None, None);
    let mut order = RandomOrderDomainService::new(1);
    let groups = catalogue.groups().iter();
    let offered = groups
        .filter(|group| group.kind() == PracticeKindEnum::Combinations)
        .flat_map(PracticeGroupValueObject::items);

    for name in offered {
        let spot = spot(PracticeKindEnum::Combinations, name);
        let mut write = |step| text.write(&spot, step, &mut order).words;
        let holds = |word: &String| word.contains(name.as_str());

        assert!(!write(LadderStepEnum::Keys).is_empty(), "{name}");
        assert!(!write(LadderStepEnum::Combinations).is_empty(), "{name}");
        let words = write(LadderStepEnum::Words);
        assert!(!words.is_empty() && words.iter().all(holds), "{words:?}");
        assert!(words.iter().all(|word| list.words().contains(word)));
        let mixed = write(LadderStepEnum::Mixed);
        assert!(mixed.iter().any(holds), "{mixed:?}");
        assert!(!mixed.iter().all(holds), "{mixed:?}");
    }
}
