//! One line of the journal file.

use serde::{Deserialize, Serialize};

use super::ladder_record::{LadderStartRecord, LadderStepRecord};
use super::practice_record::{PracticeKindRecord, PracticeRecord};
use crate::core::domain::test_end_enum::TestEndEnum;

/// The version of the line format.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8", deny_unknown_fields)]
pub(crate) struct VersionRecord;

const VERSION: u8 = 1;
/// The field of a key that was let go.
const RELEASE: &[u8] = br#""kind":"release""#;
/// That field ends before so many bytes of a line.
const BEGIN: usize = 128;

impl From<VersionRecord> for u8 {
    fn from(_: VersionRecord) -> Self {
        VERSION
    }
}

impl TryFrom<u8> for VersionRecord {
    type Error = &'static str;

    fn try_from(version: u8) -> Result<Self, Self::Error> {
        (version == VERSION)
            .then_some(Self)
            .ok_or("v is not a known version")
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ModeRecord {
    Normal,
    Practice,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyKindRecord {
    Press,
    Release,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TestEndRecord {
    Time,
    Stopped,
}

impl From<TestEndEnum> for TestEndRecord {
    fn from(ended: TestEndEnum) -> Self {
        match ended {
            TestEndEnum::Time => Self::Time,
            TestEndEnum::Stopped => Self::Stopped,
        }
    }
}

impl From<TestEndRecord> for TestEndEnum {
    fn from(ended: TestEndRecord) -> Self {
        match ended {
            TestEndRecord::Time => Self::Time,
            TestEndRecord::Stopped => Self::Stopped,
        }
    }
}

/// A fact as it is written.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum JournalLineRecord {
    TestStarted {
        v: VersionRecord,
        test: String,
        mode: ModeRecord,
        /// Only for practice of a choice.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        practice: Option<PracticeRecord>,
        /// Only for practice by steps.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        steps: Option<LadderStartRecord>,
        seconds: u16,
        started_at: String,
        words: Vec<String>,
    },
    Key {
        v: VersionRecord,
        test: String,
        seq: u32,
        kind: KeyKindRecord,
        at_ms: u32,
        expected: char,
        typed: String,
        word: u32,
        position: u32,
        correction: bool,
    },
    LineAdded {
        v: VersionRecord,
        test: String,
        what: PracticeKindRecord,
        name: String,
        step: LadderStepRecord,
        words: Vec<String>,
    },
    TestFinished {
        v: VersionRecord,
        test: String,
        ended: TestEndRecord,
        elapsed_ms: u32,
    },
}

impl JournalLineRecord {
    /// Whether a line holds the release of a key, found without reading the line whole.
    pub(crate) fn is_release(line: &[u8]) -> bool {
        let begin = line.get(..BEGIN).unwrap_or(line);
        // WHY: inside a text the quotes would stand after a backslash, so only the field itself fits.
        begin.windows(RELEASE.len()).any(|held| held == RELEASE)
    }
}

#[cfg(test)]
#[path = "journal_line_record_test.rs"]
mod journal_line_record_test;
