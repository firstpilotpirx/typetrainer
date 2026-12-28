use std::sync::{Arc, Mutex};

use super::ShowResultsUseCase;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

#[test]
fn only_a_finished_test_has_results() {
    let history: Arc<Mutex<TestHistoryAggregateRoot>> = Arc::default();
    let show = ShowResultsUseCase::new(Arc::clone(&history));
    let test = TestIdValueObject::from_numbers(1, 1);
    let record = |fact| history.lock().unwrap().apply(fact);

    assert_eq!(show.execute(&test), None);
    record(JournalRecordEnum::TestStarted {
        test: test.clone(),
        start: TestStartValueObject {
            length: TestLengthEnum::Short,
            started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
            words: TestWordsValueObject::new(vec!["their".to_owned()]),
        },
    });
    assert_eq!(show.execute(&test), None);
    record(JournalRecordEnum::TestFinished {
        test: test.clone(),
        ending: TestEndingValueObject {
            ended: TestEndEnum::Time,
            elapsed_ms: 60_000,
        },
    });
    assert_eq!(show.execute(&test).unwrap().speed, 0);
}
