use std::io::{self, ErrorKind, Write};
use std::sync::Arc;

use serde_json::Value;

use super::{ShowStatisticsUseCase, StatsCommand, StatsRequest};
use crate::WordListValueObject;
use crate::adapters::primary::statistics::http::{
    spot_statistics_request::SpotKindRequest,
    statistics_request::{PeriodRequest, StatisticsKindRequest},
};
use crate::lib_test::{Outside, Recorded, WHOLE, facts_of, presses, start_of_text};

const TEXT: &str = "their there";

/// The command after each word was typed twice.
fn command() -> StatsCommand {
    let list = WordListValueObject::from_entries(TEXT.split(' ')).unwrap();
    let text = [TEXT; 2].join(" ");
    let start = start_of_text("2026-06-30", &text);
    let facts = facts_of(1, &start, presses(&text, &text, 1), WHOLE);
    let journal = Arc::new(Recorded(facts));
    let today = Arc::new(Outside::default());
    StatsCommand::new(ShowStatisticsUseCase::new(&list, journal, today))
}

fn request(rows: usize, word: Option<&str>) -> StatsRequest {
    StatsRequest {
        period: PeriodRequest::Day,
        of: StatisticsKindRequest::Tests,
        what: word.map(|_| SpotKindRequest::Words),
        name: word.map(str::to_owned),
        rows,
    }
}

fn printed(request: &StatsRequest) -> Value {
    let mut out = Vec::new();
    command().run(request, &mut out).unwrap();
    assert_eq!(out.last(), Some(&b'\n'));
    serde_json::from_slice(&out).unwrap()
}

#[test]
fn prints_the_first_rows_or_all() {
    let words = |rows| {
        let words = &printed(&request(rows, None))["words"];
        (
            words["count"].clone(),
            words["rows"].as_array().unwrap().len(),
        )
    };

    assert_eq!(words(1), (2.into(), 1));
    assert_eq!(words(0), (2.into(), 2));
}

#[test]
fn prints_one_word_without_tables() {
    let word = printed(&request(1, Some("their")));

    assert_eq!(word["points"].as_array().unwrap().len(), 1);
    assert!(word.get("words").is_none());
}

/// A stream that takes nothing for this reason.
struct Refusing(ErrorKind);

impl Write for Refusing {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(self.0.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_closed_stream_is_no_failure_and_a_full_disk_is() {
    let ended = |kind| {
        command()
            .run(&request(0, None), &mut Refusing(kind))
            .is_ok()
    };

    assert!(ended(ErrorKind::BrokenPipe));
    assert!(!ended(ErrorKind::StorageFull));
}
