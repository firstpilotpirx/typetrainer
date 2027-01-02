//! Typing tests: words, journal and results.

#![forbid(unsafe_code)]

mod adapters;
mod core;
mod typing_config;

pub use core::application::journal_error::JournalError;
pub use core::application::journal_repository::JournalRepository;
pub use core::application::page_settings_error::PageSettingsError;
pub use core::application::page_settings_repository::PageSettingsRepository;
pub use core::application::random_error::RandomError;
pub use core::application::random_service::RandomService;
pub use core::application::start_typing_error::StartTypingError;
pub use core::application::today_service::TodayService;
pub use core::application::typing_ports::TypingPorts;
pub use core::application::word_list_error::WordListError;
pub use core::application::word_list_repository::WordListRepository;
pub use core::domain::journal_record_enum::JournalRecordEnum;
pub use core::domain::key_event_value_object::KeyEventValueObject;
pub use core::domain::key_kind_enum::KeyKindEnum;
pub use core::domain::key_place_value_object::KeyPlaceValueObject;
pub use core::domain::keyboard_enum::KeyboardEnum;
pub use core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
pub use core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
pub use core::domain::ladder::ladder_step_enum::LadderStepEnum;
pub use core::domain::ladder::lesson_mark_value_object::LessonMarkValueObject;
pub use core::domain::layout::layout_enum::LayoutEnum;
pub use core::domain::page_settings_change_value_object::PageSettingsChangeValueObject;
pub use core::domain::page_settings_value_object::PageSettingsValueObject;
pub use core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
pub use core::domain::practice::practice_error::PracticeError;
pub use core::domain::practice::practice_kind_enum::PracticeKindEnum;
pub use core::domain::practice::practice_way_enum::PracticeWayEnum;
pub use core::domain::start_time_value_object::StartTimeValueObject;
pub use core::domain::test_end_enum::TestEndEnum;
pub use core::domain::test_ending_value_object::TestEndingValueObject;
pub use core::domain::test_id_value_object::TestIdValueObject;
pub use core::domain::test_length_value_object::TestLengthValueObject;
pub use core::domain::test_start_value_object::TestStartValueObject;
pub use core::domain::test_words_value_object::TestWordsValueObject;
pub use core::domain::typed_key_value_object::TypedKeyValueObject;
pub use core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
pub use core::domain::word_list_value_object::WordListValueObject;
pub use typing_config::{StatsRequest, TypingConfig};

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
