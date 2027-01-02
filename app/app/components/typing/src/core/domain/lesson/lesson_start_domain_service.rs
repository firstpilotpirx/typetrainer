//! What a lesson trains.

use super::lesson_catalogue_domain_service::LessonCatalogueDomainService;
use super::lesson_choice_enum::LessonChoiceEnum;
use crate::core::domain::ladder::ladder_pick_policy::LadderPickPolicy;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_error::PracticeError;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::practice::practice_text_domain_service::fill;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// How many random words one lesson of words trains.
const WORDS_OF_A_LESSON: usize = 6;
/// The group of words of any length, which is no lesson.
const EVERY: &str = "all";

/// Begins lessons.
#[derive(Debug)]
pub(crate) struct LessonStartDomainService;

impl LessonStartDomainService {
    /// The start of a lesson without a line yet.
    pub(crate) fn start(
        catalogue: &PracticeCatalogueValueObject,
        kind: PracticeKindEnum,
        choice: LessonChoiceEnum,
        capitals: bool,
        order: &mut RandomOrderDomainService,
    ) -> Result<LadderStartValueObject, PracticeError> {
        if capitals && !kind.has_capitals() {
            return Err(PracticeError::NoCapitals);
        }
        let (items, mix) = match choice {
            LessonChoiceEnum::Items(items) => (items, None),
            LessonChoiceEnum::Mix(group) => {
                (items_of_mix(catalogue, kind, &group, order)?, Some(group))
            }
        };
        let spots = items.into_iter();
        let spots = spots.map(|name| SpotKeyValueObject::new(kind, name));
        Ok(LadderStartValueObject {
            spots: LadderPickPolicy::checked(catalogue, spots.collect())?,
            lines: Vec::new(),
            lesson: Some(LessonMarkValueObject { capitals, mix }),
        })
    }
}

fn items_of_mix(
    catalogue: &PracticeCatalogueValueObject,
    kind: PracticeKindEnum,
    group: &str,
    order: &mut RandomOrderDomainService,
) -> Result<Vec<String>, PracticeError> {
    let is_words = kind == PracticeKindEnum::Words;
    let known = catalogue.named(kind, group);
    if known.is_none() || (is_words && group == EVERY) {
        return Err(PracticeError::UnknownGroup {
            group: group.to_owned(),
        });
    }
    let courses = LessonCatalogueDomainService::courses(catalogue);
    let mut of_kind = courses.iter().filter(|course| course.kind == kind);
    let lesson = of_kind
        .find_map(|course| course.mix(group))
        .ok_or(PracticeError::NoWord)?;
    if !is_words {
        return Ok(lesson.items.clone());
    }
    let words = catalogue.word_lists(kind, group).swap_remove(0);
    let mut picked = Vec::new();
    fill(
        &mut picked,
        &words,
        WORDS_OF_A_LESSON.min(words.len()),
        order,
    );
    Ok(picked)
}

#[cfg(test)]
#[path = "lesson_start_domain_service_test.rs"]
mod lesson_start_domain_service_test;
