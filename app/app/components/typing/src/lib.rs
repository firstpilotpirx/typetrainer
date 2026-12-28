//! Typing tests: words, journal and results.

#![forbid(unsafe_code)]

mod adapters;
mod core;
mod typing_config;

pub use core::application::journal_error::JournalError;
pub use core::application::journal_repository::JournalRepository;
pub use core::application::random_error::RandomError;
pub use core::application::random_service::RandomService;
pub use core::application::start_typing_error::StartTypingError;
pub use core::application::typing_ports::TypingPorts;
pub use core::application::word_list_error::WordListError;
pub use core::application::word_list_repository::WordListRepository;
pub use core::domain::test_words_value_object::TestWordsValueObject;
pub use core::domain::word_list_value_object::WordListValueObject;
pub use typing_config::TypingConfig;
