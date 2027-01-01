use clap::{Args as _, Command};

use super::StatsOptionsRequest;

#[test]
fn the_help_names_the_views_and_what_counts_without_options() {
    let mut command = StatsOptionsRequest::augment_args(Command::new("stats"));

    let help = command.render_long_help().to_string();

    for named in ["typing", "weak", "[default: month]", "[default: tests]"] {
        assert!(help.contains(named), "{named}: {help}");
    }
}
