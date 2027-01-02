use owo_colors::OwoColorize as _;

use super::TerminalStyleConfig;

fn detect(flag: bool, terminal: bool, variables: &[(&str, &str)]) -> TerminalStyleConfig {
    TerminalStyleConfig::detect(flag, terminal, |name| {
        variables
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| (*value).to_owned())
    })
}

#[test]
fn colors_a_terminal() {
    let colored = TerminalStyleConfig::new(true);

    assert_eq!(detect(false, true, &[]), colored);
    assert_eq!(detect(false, true, &[("NO_COLOR", "")]), colored);
    assert_eq!(detect(false, false, &[("FORCE_COLOR", "1")]), colored);
}

#[test]
fn stays_plain_when_color_is_not_wanted_or_not_possible() {
    let plain = TerminalStyleConfig::new(false);

    assert_eq!(detect(false, false, &[]), plain);
    assert_eq!(detect(true, true, &[]), plain);
    assert_eq!(detect(false, true, &[("TERM", "dumb")]), plain);
    assert_eq!(
        detect(false, true, &[("NO_COLOR", "1"), ("FORCE_COLOR", "1")]),
        plain
    );
}

#[test]
fn colors_every_piece_or_none() {
    let pieces = |style: TerminalStyleConfig| {
        [
            style.success("x"),
            style.info("x"),
            style.warning("x"),
            style.failure("x"),
            style.path("x"),
            style.fault("x"),
            style.detail("x"),
        ]
    };

    assert_eq!(
        pieces(TerminalStyleConfig::new(false)),
        ["✓ x", "● x", "⚠ x", "✗ x", "x", "x", "x"]
    );
    assert_eq!(
        pieces(TerminalStyleConfig::new(true)),
        [
            format!("{} x", "✓".green().bold()),
            format!("{} x", "●".cyan().bold()),
            format!("{} x", "⚠".yellow().bold()),
            format!("{} {}", "✗".red().bold(), "x".bold()),
            "x".cyan().to_string(),
            "x".red().to_string(),
            "x".dimmed().to_string(),
        ]
    );
}
