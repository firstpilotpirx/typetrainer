use std::sync::{Arc, Mutex};

use super::{ShowResultsUseCase, TestHistoryAggregateRoot, TestIdValueObject};
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::lib_test::{WHOLE, start};

#[test]
fn only_a_finished_test_has_results() {
    let history: Arc<Mutex<TestHistoryAggregateRoot>> = Arc::default();
    let show = ShowResultsUseCase::new(Arc::clone(&history));
    let test = TestIdValueObject::from_numbers(1, 1);
    let record = |fact| history.lock().unwrap().apply(fact);

    assert_eq!(show.execute(&test), None);
    record(JournalRecordEnum::TestStarted {
        test: test.clone(),
        start: start("their"),
    });
    assert_eq!(show.execute(&test), None);
    record(JournalRecordEnum::TestFinished {
        test: test.clone(),
        ending: WHOLE,
    });
    assert_eq!(show.execute(&test).unwrap().speed, 0);
}
