//! The practice on the first line of a test.

use serde::{Deserialize, Serialize};

use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::practice::practice_error::PracticeError;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PracticeKindRecord {
    Letters,
    Combinations,
    Words,
    Numbers,
    Symbols,
}

/// What was trained, as it is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PracticeRecord {
    what: PracticeKindRecord,
    group: String,
    chosen: Vec<String>,
    capitals: bool,
}

impl From<&PracticeChoiceValueObject> for PracticeRecord {
    fn from(choice: &PracticeChoiceValueObject) -> Self {
        Self {
            what: match choice.kind() {
                PracticeKindEnum::Letters => PracticeKindRecord::Letters,
                PracticeKindEnum::Combinations => PracticeKindRecord::Combinations,
                PracticeKindEnum::Words => PracticeKindRecord::Words,
                PracticeKindEnum::Numbers => PracticeKindRecord::Numbers,
                PracticeKindEnum::Symbols => PracticeKindRecord::Symbols,
            },
            group: choice.group().to_owned(),
            chosen: choice.chosen().to_vec(),
            capitals: choice.capitals(),
        }
    }
}

impl TryFrom<PracticeRecord> for PracticeChoiceValueObject {
    type Error = PracticeError;

    fn try_from(record: PracticeRecord) -> Result<Self, Self::Error> {
        let kind = match record.what {
            PracticeKindRecord::Letters => PracticeKindEnum::Letters,
            PracticeKindRecord::Combinations => PracticeKindEnum::Combinations,
            PracticeKindRecord::Words => PracticeKindEnum::Words,
            PracticeKindRecord::Numbers => PracticeKindEnum::Numbers,
            PracticeKindRecord::Symbols => PracticeKindEnum::Symbols,
        };
        Self::new(kind, record.group, record.chosen, record.capitals)
    }
}

#[cfg(test)]
#[path = "practice_record_test.rs"]
mod practice_record_test;
