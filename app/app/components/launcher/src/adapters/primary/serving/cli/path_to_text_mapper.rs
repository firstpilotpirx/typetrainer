//! How the messages name a file.

use std::path::Path;

/// The path as the user writes it, with `~` for the home folder.
pub(crate) fn short_path(home: &Path, file: &Path) -> String {
    file.strip_prefix(home).map_or_else(
        |_| file.display().to_string(),
        |inner| format!("~/{}", inner.display()),
    )
}

#[cfg(test)]
#[path = "path_to_text_mapper_test.rs"]
mod path_to_text_mapper_test;
