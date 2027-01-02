//! Practice by steps in the journal.

use serde::{Deserialize, Serialize};

use super::practice_record::{PracticeKindRecord, recorded_kind};
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;
use crate::core::domain::layout_enum::LayoutEnum;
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

/// Where the letters were.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayoutRecord {
    Qwerty,
    Colemak,
    ColemakDh,
    Dvorak,
}

impl From<LayoutEnum> for LayoutRecord {
    fn from(layout: LayoutEnum) -> Self {
        match layout {
            LayoutEnum::Qwerty => Self::Qwerty,
            LayoutEnum::Colemak => Self::Colemak,
            LayoutEnum::ColemakDh => Self::ColemakDh,
            LayoutEnum::Dvorak => Self::Dvorak,
        }
    }
}

impl From<LayoutRecord> for LayoutEnum {
    fn from(layout: LayoutRecord) -> Self {
        match layout {
            LayoutRecord::Qwerty => Self::Qwerty,
            LayoutRecord::Colemak => Self::Colemak,
            LayoutRecord::ColemakDh => Self::ColemakDh,
            LayoutRecord::Dvorak => Self::Dvorak,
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

/// The mark of a lesson.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LessonMarkRecord {
    capitals: bool,
    /// The group of a mix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mix: Option<String>,
}

/// Every picked mistake and the first lines, as they are written.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderStartRecord {
    spots: Vec<SpotRecord>,
    lines: Vec<LadderLineRecord>,
    /// Left out of the line when it is no lesson, as in the lines of older versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lesson: Option<LessonMarkRecord>,
    /// Left out of the line when no letter is trained, and in the lines of older versions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    layout: Option<LayoutRecord>,
}

impl From<&LessonMarkValueObject> for LessonMarkRecord {
    fn from(lesson: &LessonMarkValueObject) -> Self {
        Self {
            capitals: lesson.capitals,
            mix: lesson.mix.clone(),
        }
    }
}

impl From<LessonMarkRecord> for LessonMarkValueObject {
    fn from(record: LessonMarkRecord) -> Self {
        Self {
            capitals: record.capitals,
            mix: record.mix,
        }
    }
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
            lesson: steps.lesson.as_ref().map(LessonMarkRecord::from),
            layout: steps.layout.map(LayoutRecord::from),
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
            lesson: record.lesson.map(LessonMarkValueObject::from),
            layout: record.layout.map(LayoutEnum::from),
        }
    }
}

#[cfg(test)]
#[path = "ladder_record_test.rs"]
mod ladder_record_test;
