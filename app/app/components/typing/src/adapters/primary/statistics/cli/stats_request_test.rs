use clap::error::ErrorKind;
use clap::{Args as _, Command, FromArgMatches as _};

use super::{PeriodRequest, StatisticsKindRequest, StatsRequest, StatsWishRequest};
use crate::PracticeKindEnum;

fn read(options: &[&str]) -> Result<StatsRequest, clap::Error> {
    let command = StatsRequest::augment_args(Command::new("stats").no_binary_name(true));
    StatsRequest::from_arg_matches(&command.try_get_matches_from(options)?)
}

#[test]
fn without_options_it_asks_for_the_worst_of_the_tests_of_the_month() {
    let request = read(&[]).unwrap();

    assert!(matches!(request.period, PeriodRequest::Month));
    assert!(matches!(
        request.wish,
        StatsWishRequest::Typing(StatisticsKindRequest::Tests)
    ));
    assert_eq!(request.limit, Some(20));
    assert_eq!(read(&["--rows", "0"]).unwrap().limit, None);
}

#[test]
fn a_table_and_a_name_go_together() {
    let th = read(&["--what", "combinations", "--name", "th"]).unwrap();
    let StatsWishRequest::Spot(StatisticsKindRequest::Tests, spot) = th.wish else {
        panic!("no spot: {th:?}");
    };
    assert_eq!(
        (spot.kind, spot.name.as_str()),
        (PracticeKindEnum::Combinations, "th")
    );

    for alone in [["--what", "letters"], ["--name", "r"]] {
        let error = read(&alone).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }
}

#[test]
fn options_that_do_not_go_with_a_view_are_refused_with_the_reason() {
    let spot = ["--what", "letters", "--name", "r"];
    for (view, others, named) in [
        ("weak", ["--of", "tests"].as_slice(), "--of"),
        ("weak", &spot, "--what"),
        ("tests", &spot, "--what"),
    ] {
        let error = read(&[["--view", view].as_slice(), others].concat()).unwrap_err();

        assert_eq!(error.kind(), ErrorKind::ArgumentConflict, "{view}");
        let reason = error.to_string();
        assert!(reason.contains(named) && reason.contains(view), "{reason}");
    }
}

#[test]
fn the_weak_spots_and_the_tests_have_views_of_their_own() {
    let wish = |options: &[&str]| read(options).unwrap().wish;

    assert!(matches!(wish(&["--view", "weak"]), StatsWishRequest::Weak));
    assert!(matches!(
        wish(&["--view", "tests", "--of", "practice"]),
        StatsWishRequest::Tests(StatisticsKindRequest::Practice)
    ));
}
