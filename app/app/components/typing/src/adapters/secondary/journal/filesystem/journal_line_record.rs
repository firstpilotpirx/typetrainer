//! One line of the journal file.

use serde::{Deserialize, Serialize};

use super::practice_record::PracticeRecord;

/// The version of the line format.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(into = "u8", try_from = "u8", deny_unknown_fields)]
pub(crate) struct VersionRecord;

const VERSION: u8 = 1;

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

/// A fact as it is written.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum JournalLineRecord {
    TestStarted {
        v: VersionRecord,
        test: String,
        mode: ModeRecord,
        /// Only for practice.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        practice: Option<PracticeRecord>,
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
    TestFinished {
        v: VersionRecord,
        test: String,
        ended: TestEndRecord,
        elapsed_ms: u32,
    },
}

#[cfg(test)]
#[path = "journal_line_record_test.rs"]
mod journal_line_record_test;
