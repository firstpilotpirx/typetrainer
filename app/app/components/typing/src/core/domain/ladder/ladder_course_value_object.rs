//! How far every mistake of a practice came.

use super::ladder_start_value_object::LadderStartValueObject;
use super::ladder_step_enum::LadderStepEnum;
use super::ladder_step_policy::LadderStepPolicy;
use super::line_share_domain_service::LineShareDomainService;
use super::trained_mistake_value_object::TrainedMistakeValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The state of a practice after its keys.
#[derive(Debug)]
pub(crate) struct LadderCourseValueObject {
    /// In the order of the turns.
    standings: Vec<Standing>,
    /// Whose turn the last line was.
    last_turn: Option<usize>,
    last_share: Option<SamplesValueObject>,
    is_lesson: bool,
}

/// Where one mistake stands.
#[derive(Debug)]
struct Standing {
    spot: SpotKeyValueObject,
    step: LadderStepEnum,
    passed: bool,
    /// Of its first line and of the last one that counts.
    shares: Option<(SamplesValueObject, SamplesValueObject)>,
}

impl LadderCourseValueObject {
    /// The course of the lines made so far, as far as they are typed.
    pub(crate) fn after(
        start: &LadderStartValueObject,
        keys: &[KeyEventValueObject],
        length: TestLengthValueObject,
    ) -> Self {
        let mut standings = Standing::at_first(start);
        let shares = LineShareDomainService::count(&start.lines, keys, length);
        for (line, &share) in start.lines.iter().zip(&shares) {
            if let Some(standing) = standings.iter_mut().find(|one| one.spot == line.spot) {
                standing.add(line.step, share);
            }
        }
        let last = start.lines.last();
        Self {
            last_turn: last.and_then(|line| standings.iter().position(|one| one.spot == line.spot)),
            last_share: shares.last().copied(),
            standings,
            is_lesson: start.is_lesson(),
        }
    }

    /// The mistake and the step of the next line: the next one in turn that has not passed. When
    /// all have, they go on with the last step. `None` only without a mistake.
    pub(crate) fn next_turn(&self) -> Option<(&SpotKeyValueObject, LadderStepEnum)> {
        let after_last = self.last_turn.map_or(0, |turn| turn + 1);
        let (before, after) = self.standings.split_at_checked(after_last)?;
        let mut in_turn = after.iter().chain(before);
        let first = in_turn.clone().next()?;
        let next = in_turn.find(|one| !one.passed).unwrap_or(first);
        Some((&next.spot, next.step))
    }

    /// Whether it is a lesson whose every mistake has passed.
    pub(crate) fn is_over(&self) -> bool {
        self.is_lesson && self.standings.iter().all(|one| one.passed)
    }

    /// The share of the last finished line in thousandths of a percent.
    pub(crate) fn last_right(&self) -> Option<u32> {
        self.last_share.map(SamplesValueObject::right_share)
    }

    /// How far every mistake with a finished line came, in the order of the turns.
    pub(crate) fn trained(&self) -> Vec<TrainedMistakeValueObject> {
        let trained = self.standings.iter().filter_map(Standing::summary);
        trained.collect()
    }
}

impl Standing {
    /// Every mistake before its first line: a mix has only the last step.
    fn at_first(start: &LadderStartValueObject) -> Vec<Self> {
        let is_mix = start.lesson.as_ref().is_some_and(|one| one.mix.is_some());
        let step = if is_mix {
            LadderStepEnum::Mixed
        } else {
            LadderStepEnum::Keys
        };
        let spots = start.spots.iter().cloned();
        spots.map(|spot| Self::new(spot, step)).collect()
    }

    fn new(spot: SpotKeyValueObject, step: LadderStepEnum) -> Self {
        Self {
            spot,
            step,
            passed: false,
            shares: None,
        }
    }

    /// Takes in a finished line; after the last step was passed nothing changes.
    fn add(&mut self, line: LadderStepEnum, share: SamplesValueObject) {
        if self.passed {
            return;
        }
        let first = self.shares.map_or(share, |(first, _)| first);
        self.shares = Some((first, share));
        let step = LadderStepPolicy::after(self.step, line, share);
        self.passed = step.is_none();
        self.step = step.unwrap_or(LadderStepEnum::Mixed);
    }

    fn summary(&self) -> Option<TrainedMistakeValueObject> {
        let (first, last) = self.shares?;
        Some(TrainedMistakeValueObject {
            spot: self.spot.clone(),
            first_right: first.right_share(),
            last_right: last.right_share(),
            step: self.step,
            passed: self.passed,
        })
    }
}

#[cfg(test)]
#[path = "ladder_course_value_object_test.rs"]
mod ladder_course_value_object_test;
