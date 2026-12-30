use clap::error::ErrorKind;
use clap::{Args as _, Command, FromArgMatches as _};

use super::{PeriodRequest, StatisticsKindRequest, StatsRequest};
use crate::PracticeKindEnum;

fn read(options: &[&str]) -> Result<StatsRequest, clap::Error> {
    let command = StatsRequest::augment_args(Command::new("stats").no_binary_name(true));
    StatsRequest::from_arg_matches(&command.try_get_matches_from(options)?)
}

#[test]
fn without_options_it_asks_for_the_worst_of_the_tests_of_the_month() {
    let request = read(&[]).unwrap();

    assert!(matches!(request.period, PeriodRequest::Month));
    assert!(matches!(request.of, StatisticsKindRequest::Tests));
    assert_eq!(request.limit(), Some(20));
    assert!(request.spot().is_none());
    assert_eq!(read(&["--rows", "0"]).unwrap().limit(), None);
}

#[test]
fn a_table_and_a_name_go_together() {
    let spot = read(&["--what", "combinations", "--name", "th"])
        .unwrap()
        .spot()
        .unwrap();
    assert_eq!(
        (spot.kind, spot.name.as_str()),
        (PracticeKindEnum::Combinations, "th")
    );

    for alone in [["--what", "letters"], ["--name", "r"]] {
        let error = read(&alone).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }
}
