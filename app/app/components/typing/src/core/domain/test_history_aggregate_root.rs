//! Every test the trainer knows.

use std::collections::{HashMap, VecDeque};

use super::journal_record_enum::JournalRecordEnum;
use super::key_batch_value_object::KeyBatchValueObject;
use super::lesson::lesson_progress_value_object::LessonProgressValueObject;
use super::recent_words_value_object::RecentWordsValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_id_value_object::TestIdValueObject;
use super::test_start_value_object::TestStartValueObject;
use super::typing_result_value_object::TypingResultValueObject;
use super::typing_test_entity::TypingTestEntity;
use super::unfinished_test_entity::UnfinishedTestEntity;
use super::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;
use super::word_list_value_object::WordListValueObject;

/// How many new tests without a key are remembered.
const UNTYPED_TESTS: usize = 100;

/// The tests by how far the user got. It says which facts to record and changes only by facts
/// that are recorded, so the same journal always gives the same history.
#[derive(Debug, Default)]
pub(crate) struct TestHistoryAggregateRoot {
    untyped: VecDeque<TypingTestEntity>,
    unfinished: HashMap<TestIdValueObject, UnfinishedTestEntity>,
    finished: HashMap<TestIdValueObject, TypingResultValueObject>,
    recent: RecentWordsValueObject,
    spots: WeakSpotTotalsValueObject,
    lessons: LessonProgressValueObject,
}

impl TestHistoryAggregateRoot {
    /// A history without tests that counts the weak spots of the words of a list.
    pub(crate) fn new(list: &WordListValueObject) -> Self {
        Self {
            spots: WeakSpotTotalsValueObject::new(list),
            ..Self::default()
        }
    }

    /// The weak spots of the finished tests.
    pub(crate) fn spots(&self) -> &WeakSpotTotalsValueObject {
        &self.spots
    }

    /// What the finished practice by steps passed.
    pub(crate) fn lessons(&self) -> &LessonProgressValueObject {
        &self.lessons
    }

    pub(crate) fn recent(&self) -> &RecentWordsValueObject {
        &self.recent
    }

    /// Remembers a test that was given to the user and is not typed yet.
    pub(crate) fn offer(&mut self, test: TypingTestEntity) {
        self.untyped.push_back(test);
        if self.untyped.len() > UNTYPED_TESTS {
            self.untyped.pop_front();
        }
    }

    pub(crate) fn result(&self, test: &TestIdValueObject) -> Option<&TypingResultValueObject> {
        self.finished.get(test)
    }

    /// A test that was begun and has not ended.
    pub(crate) fn unfinished(&self, test: &TestIdValueObject) -> Option<&UnfinishedTestEntity> {
        self.unfinished.get(test)
    }

    /// The facts to record for new keys of a test, without the keys it already has; `None` for
    /// the first keys of a test without its start.
    pub(crate) fn typed(
        &self,
        test: &TestIdValueObject,
        start: Option<TestStartValueObject>,
        keys: KeyBatchValueObject,
    ) -> Option<Vec<JournalRecordEnum>> {
        if keys.is_empty() || self.finished.contains_key(test) {
            return Some(Vec::new());
        }
        let known = self.unfinished.get(test);
        let mut records = Vec::new();
        if known.is_none() {
            records.push(JournalRecordEnum::TestStarted {
                test: test.clone(),
                start: self.own_start(test, start?),
            });
        }
        let last = known.and_then(UnfinishedTestEntity::last_seq);
        records.extend(keys.after(last).map(|key| JournalRecordEnum::Key {
            test: test.clone(),
            key,
        }));
        Some(records)
    }

    /// The start with the length and words the trainer gave, when it still knows them.
    fn own_start(
        &self,
        test: &TestIdValueObject,
        start: TestStartValueObject,
    ) -> TestStartValueObject {
        match self.untyped.iter().find(|given| given.id() == test) {
            Some(given) => TestStartValueObject {
                length: given.length(),
                words: given.words().clone(),
                practice: given.practice().cloned(),
                steps: given.steps().cloned(),
                ..start
            },
            None => start,
        }
    }

    /// The fact to record for the end of a test; `None` when the test was not begun or has ended.
    pub(crate) fn ended(
        &self,
        test: &TestIdValueObject,
        ending: TestEndingValueObject,
    ) -> Option<JournalRecordEnum> {
        self.unfinished
            .contains_key(test)
            .then(|| JournalRecordEnum::TestFinished {
                test: test.clone(),
                ending,
            })
    }

    /// Takes in a recorded fact; one that is known or fits no test changes nothing.
    pub(crate) fn apply(&mut self, record: JournalRecordEnum) {
        match record {
            JournalRecordEnum::TestStarted { test, start } => self.begin(test, start),
            record @ (JournalRecordEnum::Key { .. } | JournalRecordEnum::LineAdded { .. }) => {
                if let Some(unfinished) = self.unfinished.get_mut(record.test()) {
                    unfinished.take(record);
                }
            }
            JournalRecordEnum::TestFinished { test, ending } => {
                if let Some(unfinished) = self.unfinished.remove(&test) {
                    self.spots.add(unfinished.start(), unfinished.keys());
                    let result = unfinished.result(ending);
                    if let (Some(steps), Some(trained)) =
                        (&unfinished.start().steps, &result.trained)
                    {
                        self.lessons.add(steps, trained);
                    }
                    self.finished.insert(test, result);
                }
            }
        }
    }

    fn begin(&mut self, test: TestIdValueObject, start: TestStartValueObject) {
        if self.unfinished.contains_key(&test) || self.finished.contains_key(&test) {
            return;
        }
        self.untyped.retain(|given| *given.id() != test);
        self.remember_words(&start);
        self.unfinished
            .insert(test, UnfinishedTestEntity::new(start));
    }

    /// Practice repeats words on purpose, so only the words of a normal test become recent.
    fn remember_words(&mut self, start: &TestStartValueObject) {
        if !start.is_practice() {
            self.recent.add(start.words.clone());
        }
    }
}

#[cfg(test)]
#[path = "test_history_aggregate_root_test.rs"]
mod test_history_aggregate_root_test;
