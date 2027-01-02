//! What is passed.

use std::collections::{HashMap, HashSet};

use super::lesson_course_value_object::LessonCourseValueObject;
use super::lesson_state_enum::LessonStateEnum;
use super::lesson_value_object::LessonValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::trained_mistake_value_object::TrainedMistakeValueObject;
use crate::core::domain::layout_enum::LayoutEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;

/// The layout something counts for; only letters count for each layout on its own.
type CountedLayout = Option<LayoutEnum>;

fn counted(kind: PracticeKindEnum, layout: LayoutEnum) -> CountedLayout {
    (kind == PracticeKindEnum::Letters).then_some(layout)
}

/// How far every item and every mix came in the finished practice by steps.
#[derive(Debug, Default)]
pub(crate) struct LessonProgressValueObject {
    items: HashMap<(CountedLayout, SpotKeyValueObject), LessonStateEnum>,
    /// The passed mixes by the kind and the name of their group.
    mixes: HashSet<(CountedLayout, PracticeKindEnum, String)>,
}

impl LessonProgressValueObject {
    /// Takes in a finished practice by steps. What passed once stays passed; a mix passes only
    /// itself, and only when all its items passed. Without a layout it counts for the normal one.
    pub(crate) fn add(
        &mut self,
        start: &LadderStartValueObject,
        trained: &[TrainedMistakeValueObject],
    ) {
        let layout = start.layout.unwrap_or_default();
        let mix = start.lesson.as_ref().and_then(|lesson| lesson.mix.as_ref());
        let Some(mix) = mix else {
            for mistake in trained {
                self.reach(mistake, layout);
            }
            return;
        };
        let passed = trained.iter().filter(|mistake| mistake.passed).count();
        if let Some(spot) = start.spots.first()
            && passed == start.spots.len()
        {
            let counted = counted(spot.kind, layout);
            self.mixes.insert((counted, spot.kind, mix.clone()));
        }
    }

    fn reach(&mut self, mistake: &TrainedMistakeValueObject, layout: LayoutEnum) {
        let spot = &mistake.spot;
        let state = if mistake.passed || self.state_of(spot, layout).is_passed() {
            LessonStateEnum::Passed
        } else {
            LessonStateEnum::Begun(mistake.step)
        };
        let counted = counted(spot.kind, layout);
        self.items.insert((counted, spot.clone()), state);
    }

    /// How far an item came in a layout, whether it is weak now or not.
    pub(crate) fn state_of(
        &self,
        spot: &SpotKeyValueObject,
        layout: LayoutEnum,
    ) -> LessonStateEnum {
        let state = self.items.get(&(counted(spot.kind, layout), spot.clone()));
        state.copied().unwrap_or(LessonStateEnum::New)
    }

    /// The course of a layout with the state of every lesson.
    pub(crate) fn shown(
        &self,
        mut course: LessonCourseValueObject,
        layout: LayoutEnum,
        totals: &WeakSpotTotalsValueObject,
    ) -> LessonCourseValueObject {
        let kind = course.kind;
        for lesson in course.parts.iter_mut().flat_map(|part| &mut part.lessons) {
            lesson.state = if lesson.mix {
                self.state_of_mix(kind, lesson, layout)
            } else {
                let spot = SpotKeyValueObject::new(kind, lesson.name.clone());
                self.state_now(&spot, layout, totals)
            };
        }
        course
    }

    fn state_of_mix(
        &self,
        kind: PracticeKindEnum,
        mix: &LessonValueObject,
        layout: LayoutEnum,
    ) -> LessonStateEnum {
        let mix = (counted(kind, layout), kind, mix.name.clone());
        if self.mixes.contains(&mix) {
            LessonStateEnum::Passed
        } else {
            LessonStateEnum::New
        }
    }

    fn state_now(
        &self,
        spot: &SpotKeyValueObject,
        layout: LayoutEnum,
        totals: &WeakSpotTotalsValueObject,
    ) -> LessonStateEnum {
        let state = self.state_of(spot, layout);
        if state.is_passed() && totals.is_mistyped(spot) {
            LessonStateEnum::Repeat
        } else {
            state
        }
    }
}

#[cfg(test)]
#[path = "lesson_progress_value_object_test.rs"]
mod lesson_progress_value_object_test;
