//! How the commands mark and color what they print.

use owo_colors::OwoColorize as _;

/// The styled pieces every command prints, colored or plain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TerminalStyleConfig {
    color: bool,
}

impl TerminalStyleConfig {
    /// A style with color on or off.
    #[must_use]
    pub(crate) const fn new(color: bool) -> Self {
        Self { color }
    }

    /// Color on a terminal, unless `--no-color`, `NO_COLOR` or `TERM=dumb` forbids it;
    /// `FORCE_COLOR=1` turns it on for a stream that is no terminal.
    #[must_use]
    pub(crate) fn detect(
        no_color_flag: bool,
        is_terminal: bool,
        env: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let set = |name: &str| env(name).is_some_and(|value| !value.is_empty());
        let forced = env("FORCE_COLOR").as_deref() == Some("1");
        let usable = is_terminal && env("TERM").as_deref() != Some("dumb");
        Self::new(!no_color_flag && !set("NO_COLOR") && (forced || usable))
    }

    /// `✓ text`: a success.
    pub(crate) fn success(self, text: &str) -> String {
        if self.color {
            format!("{} {text}", "✓".green().bold())
        } else {
            format!("✓ {text}")
        }
    }

    /// `● text`: something the user should know.
    pub(crate) fn info(self, text: &str) -> String {
        if self.color {
            format!("{} {text}", "●".cyan().bold())
        } else {
            format!("● {text}")
        }
    }

    /// `⚠ text`: something that went wrong before.
    pub(crate) fn warning(self, text: &str) -> String {
        if self.color {
            format!("{} {text}", "⚠".yellow().bold())
        } else {
            format!("⚠ {text}")
        }
    }

    /// `✗ text`: a failure.
    pub(crate) fn failure(self, text: &str) -> String {
        if self.color {
            format!("{} {}", "✗".red().bold(), text.bold())
        } else {
            format!("✗ {text}")
        }
    }

    /// A place in a file, in the color of links and paths.
    pub(crate) fn path(self, text: &str) -> String {
        if self.color {
            text.cyan().to_string()
        } else {
            text.to_owned()
        }
    }

    /// The part at fault, in red.
    pub(crate) fn fault(self, text: &str) -> String {
        if self.color {
            text.red().to_string()
        } else {
            text.to_owned()
        }
    }

    /// Less important text, dimmed.
    pub(crate) fn detail(self, text: &str) -> String {
        if self.color {
            text.dimmed().to_string()
        } else {
            text.to_owned()
        }
    }
}

#[cfg(test)]
#[path = "terminal_style_config_test.rs"]
mod terminal_style_config_test;
