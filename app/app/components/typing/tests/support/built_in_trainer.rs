//! The component as the program starts it without settings.

use std::path::Path;

use axum::Router;
use typing::TypingConfig;

/// A trainer with the built-in words and its journal in a folder.
pub(crate) async fn built_in_trainer(journal_folder: &Path) -> Router {
    let config = TypingConfig {
        words_file: None,
        journal_folder: journal_folder.to_owned(),
    };
    config.build().await.unwrap()
}
