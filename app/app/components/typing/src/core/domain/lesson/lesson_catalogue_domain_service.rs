//! The courses of a word list.

use super::lesson_course_value_object::LessonCourseValueObject;
use super::lesson_part_value_object::LessonPartValueObject;
use super::lesson_value_object::LessonValueObject;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

const EVERY: &str = "all";
const HANDS_AND_ALL: [&str; 3] = ["left-hand", "right-hand", EVERY];
/// The part of the mixes that take in more than one part.
const TOGETHER: &str = "together";

/// Makes the courses of everything the word list can train.
#[derive(Debug)]
pub(crate) struct LessonCatalogueDomainService;

impl LessonCatalogueDomainService {
    /// Every course in the order to show, its lessons all new; only letters follow the layout.
    pub(crate) fn courses(
        catalogue: &PracticeCatalogueValueObject,
        layout: LayoutEnum,
    ) -> Vec<LessonCourseValueObject> {
        let course = |(kind, parts): (_, Vec<LessonPartValueObject>)| {
            let mut parts = parts;
            parts.retain(|part| !part.lessons.is_empty());
            LessonCourseValueObject { kind, parts }
        };
        [
            (PracticeKindEnum::Letters, letters(catalogue, layout)),
            (PracticeKindEnum::Combinations, combinations(catalogue)),
            (PracticeKindEnum::Words, words(catalogue)),
            (PracticeKindEnum::Numbers, numbers(catalogue)),
            (PracticeKindEnum::Symbols, symbols(catalogue)),
        ]
        .map(course)
        .into()
    }
}

/// The rows from the home row on, each from the strong fingers outwards, and all together.
fn letters(
    catalogue: &PracticeCatalogueValueObject,
    layout: LayoutEnum,
) -> Vec<LessonPartValueObject> {
    let kind = PracticeKindEnum::Letters;
    let held = |letter: &String| catalogue.check(kind, letter).is_ok();
    let [top, home, bottom] = layout.lesson_rows();
    let rows = [("home-row", home), ("top-row", top), ("bottom-row", bottom)];
    let rows = rows.map(|(id, row)| {
        let letters: Vec<String> = row.chars().map(String::from).filter(held).collect();
        (id, letters)
    });
    let all: Vec<String> = rows.iter().flat_map(|(_, row)| row.clone()).collect();
    let mut parts: Vec<LessonPartValueObject> = rows
        .into_iter()
        .map(|(id, row)| LessonPartValueObject::with_mix(id, row))
        .collect();
    let together = LessonPartValueObject::of_items(TOGETHER, Vec::new());
    let groups = (catalogue, kind, layout);
    parts.push(with_hands(groups, together, &all));
    parts
}

fn combinations(catalogue: &PracticeCatalogueValueObject) -> Vec<LessonPartValueObject> {
    of_groups(catalogue, PracticeKindEnum::Combinations)
        .map(|group| LessonPartValueObject::with_mix(group.id(), group.items().to_vec()))
        .collect()
}

/// A mix for every length the list has words of.
fn words(catalogue: &PracticeCatalogueValueObject) -> Vec<LessonPartValueObject> {
    let lengths = of_groups(catalogue, PracticeKindEnum::Words)
        .filter(|group| group.id() != EVERY && group.available());
    let mixes = lengths.map(|group| LessonValueObject::of_mix(group.id().to_owned(), Vec::new()));
    vec![LessonPartValueObject {
        id: "words".to_owned(),
        lessons: mixes.collect(),
    }]
}

fn numbers(catalogue: &PracticeCatalogueValueObject) -> Vec<LessonPartValueObject> {
    let kind = PracticeKindEnum::Numbers;
    let digits = catalogue.signs(kind);
    let part = LessonPartValueObject::of_items("numbers", digits.to_vec());
    let groups = (catalogue, kind, LayoutEnum::default());
    vec![with_hands(groups, part, digits)]
}

fn symbols(catalogue: &PracticeCatalogueValueObject) -> Vec<LessonPartValueObject> {
    let kind = PracticeKindEnum::Symbols;
    let groups = of_groups(catalogue, kind).filter(|group| group.id() != EVERY);
    let mut parts: Vec<LessonPartValueObject> = groups
        .map(|group| LessonPartValueObject::with_mix(group.id(), group.items().to_vec()))
        .collect();
    let together = LessonPartValueObject::of_items(TOGETHER, Vec::new());
    parts.push(together.and_mix(EVERY, catalogue.signs(kind).to_vec()));
    parts
}

/// The part with a mix of each hand and one of everything.
fn with_hands(
    (catalogue, kind, layout): (&PracticeCatalogueValueObject, PracticeKindEnum, LayoutEnum),
    part: LessonPartValueObject,
    items: &[String],
) -> LessonPartValueObject {
    let groups = HANDS_AND_ALL.iter();
    groups
        .filter_map(|id| catalogue.named(kind, id, layout))
        .fold(part, |part, group| {
            let of_group = items.iter().filter(|item| group.takes(item));
            part.and_mix(group.id(), of_group.cloned().collect())
        })
}

fn of_groups(
    catalogue: &PracticeCatalogueValueObject,
    kind: PracticeKindEnum,
) -> impl Iterator<Item = &PracticeGroupValueObject> {
    let groups = catalogue.groups().iter();
    groups.filter(move |group| group.kind() == kind)
}

#[cfg(test)]
#[path = "lesson_catalogue_domain_service_test.rs"]
mod lesson_catalogue_domain_service_test;
