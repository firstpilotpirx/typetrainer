//! The practice on the first line of a test.

use serde::{Deserialize, Serialize};

use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::practice::practice_error::PracticeError;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::practice::practice_way_enum::PracticeWayEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PracticeKindRecord {
    Letters,
    Combinations,
    Words,
    Numbers,
    Symbols,
}

impl From<PracticeKindRecord> for PracticeKindEnum {
    fn from(kind: PracticeKindRecord) -> Self {
        match kind {
            PracticeKindRecord::Letters => Self::Letters,
            PracticeKindRecord::Combinations => Self::Combinations,
            PracticeKindRecord::Words => Self::Words,
            PracticeKindRecord::Numbers => Self::Numbers,
            PracticeKindRecord::Symbols => Self::Symbols,
        }
    }
}

pub(crate) fn recorded_kind(kind: PracticeKindEnum) -> PracticeKindRecord {
    match kind {
        PracticeKindEnum::Letters => PracticeKindRecord::Letters,
        PracticeKindEnum::Combinations => PracticeKindRecord::Combinations,
        PracticeKindEnum::Words => PracticeKindRecord::Words,
        PracticeKindEnum::Numbers => PracticeKindRecord::Numbers,
        PracticeKindEnum::Symbols => PracticeKindRecord::Symbols,
    }
}

/// Who picked what was trained, unless it was the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PracticeWayRecord {
    Mistakes,
}

impl PracticeWayRecord {
    fn of(way: PracticeWayEnum) -> Option<Self> {
        match way {
            PracticeWayEnum::Random => None,
            PracticeWayEnum::Mistakes => Some(Self::Mistakes),
        }
    }
}

/// What was trained, as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PracticeRecord {
    what: PracticeKindRecord,
    group: String,
    chosen: Vec<String>,
    capitals: bool,
    /// Left out of the line when it is random, as in the lines of older versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    by: Option<PracticeWayRecord>,
}

impl From<&PracticeChoiceValueObject> for PracticeRecord {
    fn from(choice: &PracticeChoiceValueObject) -> Self {
        Self {
            what: recorded_kind(choice.kind()),
            group: choice.group().to_owned(),
            chosen: choice.chosen().to_vec(),
            capitals: choice.capitals(),
            by: PracticeWayRecord::of(choice.way()),
        }
    }
}

impl TryFrom<PracticeRecord> for PracticeChoiceValueObject {
    type Error = PracticeError;

    fn try_from(record: PracticeRecord) -> Result<Self, Self::Error> {
        let choice = Self::new(
            record.what.into(),
            record.group,
            record.chosen,
            record.capitals,
        )?;
        Ok(match record.by {
            None => choice,
            Some(PracticeWayRecord::Mistakes) => choice.by_mistakes(),
        })
    }
}

#[cfg(test)]
#[path = "practice_record_test.rs"]
mod practice_record_test;
