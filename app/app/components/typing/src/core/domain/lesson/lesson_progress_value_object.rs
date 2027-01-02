//! What is passed.

use std::collections::{HashMap, HashSet};

use super::lesson_course_value_object::LessonCourseValueObject;
use super::lesson_state_enum::LessonStateEnum;
use super::lesson_value_object::LessonValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::trained_mistake_value_object::TrainedMistakeValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;

/// How far every item and every mix came in the finished practice by steps.
#[derive(Debug, Default)]
pub(crate) struct LessonProgressValueObject {
    items: HashMap<SpotKeyValueObject, LessonStateEnum>,
    /// The passed mixes by the kind and the name of their group.
    mixes: HashSet<(PracticeKindEnum, String)>,
}

impl LessonProgressValueObject {
    /// Takes in a finished practice by steps. What passed once stays passed; a mix passes only
    /// itself, and only when all its items passed.
    pub(crate) fn add(
        &mut self,
        start: &LadderStartValueObject,
        trained: &[TrainedMistakeValueObject],
    ) {
        let mix = start.lesson.as_ref().and_then(|lesson| lesson.mix.as_ref());
        let Some(mix) = mix else {
            for mistake in trained {
                self.reach(mistake);
            }
            return;
        };
        let passed = trained.iter().filter(|mistake| mistake.passed).count();
        if let Some(spot) = start.spots.first()
            && passed == start.spots.len()
        {
            self.mixes.insert((spot.kind, mix.clone()));
        }
    }

    fn reach(&mut self, mistake: &TrainedMistakeValueObject) {
        let state = if mistake.passed || self.state_of(&mistake.spot).is_passed() {
            LessonStateEnum::Passed
        } else {
            LessonStateEnum::Begun(mistake.step)
        };
        self.items.insert(mistake.spot.clone(), state);
    }

    /// How far an item came, whether it is weak now or not.
    pub(crate) fn state_of(&self, spot: &SpotKeyValueObject) -> LessonStateEnum {
        let state = self.items.get(spot);
        state.copied().unwrap_or(LessonStateEnum::New)
    }

    /// The course with the state of every lesson.
    pub(crate) fn shown(
        &self,
        mut course: LessonCourseValueObject,
        totals: &WeakSpotTotalsValueObject,
    ) -> LessonCourseValueObject {
        let kind = course.kind;
        for lesson in course.parts.iter_mut().flat_map(|part| &mut part.lessons) {
            lesson.state = self.state_now(kind, lesson, totals);
        }
        course
    }

    fn state_now(
        &self,
        kind: PracticeKindEnum,
        lesson: &LessonValueObject,
        totals: &WeakSpotTotalsValueObject,
    ) -> LessonStateEnum {
        let name = lesson.name.clone();
        if lesson.mix {
            return if self.mixes.contains(&(kind, name)) {
                LessonStateEnum::Passed
            } else {
                LessonStateEnum::New
            };
        }
        let spot = SpotKeyValueObject::new(kind, name);
        let state = self.state_of(&spot);
        if state.is_passed() && totals.is_mistyped(&spot) {
            LessonStateEnum::Repeat
        } else {
            state
        }
    }
}

#[cfg(test)]
#[path = "lesson_progress_value_object_test.rs"]
mod lesson_progress_value_object_test;
