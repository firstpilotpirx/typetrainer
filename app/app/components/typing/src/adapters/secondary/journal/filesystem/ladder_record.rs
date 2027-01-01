//! Practice by steps in the journal.

use serde::{Deserialize, Serialize};

use super::practice_record::{PracticeKindRecord, recorded_kind};
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LadderStepRecord {
    Keys,
    Combinations,
    Words,
    Mixed,
}

fn recorded_step(step: LadderStepEnum) -> LadderStepRecord {
    match step {
        LadderStepEnum::Keys => LadderStepRecord::Keys,
        LadderStepEnum::Combinations => LadderStepRecord::Combinations,
        LadderStepEnum::Words => LadderStepRecord::Words,
        LadderStepEnum::Mixed => LadderStepRecord::Mixed,
    }
}

impl From<LadderStepRecord> for LadderStepEnum {
    fn from(step: LadderStepRecord) -> Self {
        match step {
            LadderStepRecord::Keys => Self::Keys,
            LadderStepRecord::Combinations => Self::Combinations,
            LadderStepRecord::Words => Self::Words,
            LadderStepRecord::Mixed => Self::Mixed,
        }
    }
}

/// A mistake that is trained.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SpotRecord {
    what: PracticeKindRecord,
    name: String,
}

/// A line of the text and what it trains.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderLineRecord {
    pub(crate) what: PracticeKindRecord,
    pub(crate) name: String,
    pub(crate) step: LadderStepRecord,
    pub(crate) words: Vec<String>,
}

/// Every picked mistake and the first lines, as they are written.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderStartRecord {
    spots: Vec<SpotRecord>,
    lines: Vec<LadderLineRecord>,
}

impl From<&LadderLineValueObject> for LadderLineRecord {
    fn from(line: &LadderLineValueObject) -> Self {
        Self {
            what: recorded_kind(line.spot.kind),
            name: line.spot.name.clone(),
            step: recorded_step(line.step),
            words: line.words.clone(),
        }
    }
}

impl From<LadderLineRecord> for LadderLineValueObject {
    fn from(record: LadderLineRecord) -> Self {
        Self {
            spot: SpotKeyValueObject::new(record.what.into(), record.name),
            step: record.step.into(),
            words: record.words,
        }
    }
}

impl From<&LadderStartValueObject> for LadderStartRecord {
    fn from(steps: &LadderStartValueObject) -> Self {
        let spots = steps.spots.iter().map(|spot| SpotRecord {
            what: recorded_kind(spot.kind),
            name: spot.name.clone(),
        });
        Self {
            spots: spots.collect(),
            lines: steps.lines.iter().map(LadderLineRecord::from).collect(),
        }
    }
}

impl From<LadderStartRecord> for LadderStartValueObject {
    fn from(record: LadderStartRecord) -> Self {
        let spots = record.spots.into_iter();
        let lines = record.lines.into_iter();
        Self {
            spots: spots
                .map(|spot| SpotKeyValueObject::new(spot.what.into(), spot.name))
                .collect(),
            lines: lines.map(LadderLineValueObject::from).collect(),
            lesson: None,
        }
    }
}

#[cfg(test)]
#[path = "ladder_record_test.rs"]
mod ladder_record_test;
