use std::io::{self, ErrorKind, Write};
use std::sync::Arc;

use serde_json::Value;

use super::{StatisticsUseCases, StatsCommand, StatsRequest, StatsWishRequest};
use crate::adapters::primary::statistics::http::statistics_request::{
    PeriodRequest, StatisticsKindRequest,
};
use crate::core::application::today_service::TodayService;
use crate::lib_test::{Outside, Recorded, WHOLE, facts_of, presses, spot, start_of_text};
use crate::{JournalRepository, PracticeKindEnum, WordListValueObject};

const TEXT: &str = "their there";

const TESTS: StatisticsKindRequest = StatisticsKindRequest::Tests;

/// The command after each word was typed twice, and then twice with a wrong letter.
fn command() -> StatsCommand {
    let list = WordListValueObject::from_entries(TEXT.split(' ')).unwrap();
    let text = [TEXT; 2].join(" ");
    let start = start_of_text("2026-06-30", &text);
    let typed = [text.clone(), text.replace("the", "txe")];
    let facts = typed.iter().zip(1..);
    let facts = facts.map(|(typed, id)| facts_of(id, &start, presses(&text, typed, 1), WHOLE));
    let journal: Arc<dyn JournalRepository> =
        Arc::new(Recorded(facts.collect::<Vec<_>>().concat()));
    let today: Arc<dyn TodayService> = Arc::new(Outside::default());
    StatsCommand::new(StatisticsUseCases::new(&list, &journal, &today))
}

fn request(limit: Option<usize>, wish: StatsWishRequest) -> StatsRequest {
    StatsRequest {
        period: PeriodRequest::Day,
        wish,
        limit,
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
        let words = &printed(&request(rows, StatsWishRequest::Typing(TESTS)))["words"];
        (
            words["count"].clone(),
            words["rows"].as_array().unwrap().len(),
        )
    };

    assert_eq!(words(Some(1)), (2.into(), 1));
    assert_eq!(words(None), (2.into(), 2));
}

#[test]
fn prints_one_word_without_tables() {
    let word = printed(&request(
        Some(1),
        StatsWishRequest::Spot(TESTS, spot(PracticeKindEnum::Words, "their")),
    ));

    assert_eq!(word["points"].as_array().unwrap().len(), 2);
    assert!(word.get("words").is_none());
}

#[test]
fn prints_the_weak_spots_and_the_tests_with_as_many_rows() {
    let rows = |limit, wish, table: fn(&Value) -> &Value| {
        let printed = printed(&request(limit, wish));
        let table = table(&printed);
        let rows = table["rows"].as_array().unwrap().len();
        (table["count"].as_u64().unwrap(), rows)
    };
    let weak = |limit| rows(limit, StatsWishRequest::Weak, |weak| &weak["words"]);
    let tests = |limit| rows(limit, StatsWishRequest::Tests(TESTS), |tests| tests);

    assert_eq!((weak(Some(1)), weak(None)), ((2, 1), (2, 2)));
    assert_eq!((tests(Some(1)), tests(None)), ((2, 1), (2, 2)));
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
            .run(&request(None, StatsWishRequest::Weak), &mut Refusing(kind))
            .is_ok()
    };

    assert!(ended(ErrorKind::BrokenPipe));
    assert!(!ended(ErrorKind::StorageFull));
}
