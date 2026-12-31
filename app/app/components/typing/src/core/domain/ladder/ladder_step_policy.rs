//! What a typed line changes.

use super::ladder_step_enum::LadderStepEnum;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;

/// From so many percent right on, a line opens the next step.
const OPENS_FROM: u64 = 96;
/// Under so many percent right, a line leads a step back.
const BACK_UNDER: u64 = 90;

/// Leads a mistake from step to step.
#[derive(Debug)]
pub(crate) struct LadderStepPolicy;

impl LadderStepPolicy {
    /// The step of a mistake after a line, or `None` when it passed the last one. The line can be
    /// older than the step the mistake is at `now`: then it takes back nothing.
    pub(crate) fn after(
        now: LadderStepEnum,
        line: LadderStepEnum,
        share: SamplesValueObject,
    ) -> Option<LadderStepEnum> {
        if share.reaches(OPENS_FROM) {
            (line != LadderStepEnum::Mixed).then(|| now.max(line.next()))
        } else if line == now && !share.reaches(BACK_UNDER) {
            Some(now.back())
        } else {
            Some(now)
        }
    }
}

#[cfg(test)]
#[path = "ladder_step_policy_test.rs"]
mod ladder_step_policy_test;
