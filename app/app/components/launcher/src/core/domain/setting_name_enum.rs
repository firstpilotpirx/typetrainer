//! The settings the trainer knows.

/// One setting of the settings file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingNameEnum {
    Port,
    Network,
    JournalFolder,
    WordsFile,
}

impl SettingNameEnum {
    /// Every setting, in the order the user reads them.
    pub(crate) const ALL: [Self; 4] = [
        Self::Port,
        Self::Network,
        Self::JournalFolder,
        Self::WordsFile,
    ];

    /// The name in the settings file.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Port => "port",
            Self::Network => "network",
            Self::JournalFolder => "journal_folder",
            Self::WordsFile => "words_file",
        }
    }

    /// What the setting may hold.
    pub(crate) const fn allowed(self) -> &'static str {
        match self {
            Self::Port => "a number from 1024 to 65535 is needed",
            Self::Network => "true or false is needed",
            Self::JournalFolder | Self::WordsFile => {
                "a full path is needed, or one that starts with ~/"
            }
        }
    }

    /// A right value.
    pub(crate) const fn example(self) -> &'static str {
        match self {
            Self::Port => "4747",
            Self::Network => "false",
            Self::JournalFolder => "~/.local/share/typetrainer",
            Self::WordsFile => "~/words.txt",
        }
    }
}

#[cfg(test)]
#[path = "setting_name_enum_test.rs"]
mod setting_name_enum_test;
