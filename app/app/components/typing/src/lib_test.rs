//! What the unit tests share: made-up facts about a test and a computer without a disk.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use jiff::civil::{Date, date};

use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::page_settings_error::PageSettingsError;
use crate::core::application::page_settings_repository::PageSettingsRepository;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::application::statistics_ports::StatisticsPorts;
use crate::core::application::today_service::TodayService;
use crate::core::application::typing_ports::TypingPorts;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::core::application::word_list_error::WordListError;
use crate::core::application::word_list_repository::WordListRepository;
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::page_settings_change_value_object::PageSettingsChangeValueObject;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::typing_test_entity::TypingTestEntity;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::spot_list_value_object::SpotListValueObject;
use crate::core::domain::weakspot::weak_spot_value_object::WeakSpotValueObject;
use crate::{
    JournalRecordEnum, KeyEventValueObject, KeyKindEnum, KeyPlaceValueObject,
    PracticeChoiceValueObject, PracticeKindEnum, StartTimeValueObject, TestEndEnum,
    TestEndingValueObject, TestIdValueObject, TestLengthValueObject, TestStartValueObject,
    TestWordsValueObject, TypedKeyValueObject, WordListValueObject,
};

/// The end of a test of 60 seconds.
pub(crate) const WHOLE: TestEndingValueObject = TestEndingValueObject {
    ended: TestEndEnum::Time,
    elapsed_ms: 60_000,
};

/// Every kind of practice with its name in the calls.
pub(crate) const KINDS: [(&str, PracticeKindEnum); 5] = [
    ("letters", PracticeKindEnum::Letters),
    ("combinations", PracticeKindEnum::Combinations),
    ("words", PracticeKindEnum::Words),
    ("numbers", PracticeKindEnum::Numbers),
    ("symbols", PracticeKindEnum::Symbols),
];

/// A right press of `t` at the place of that number.
pub(crate) fn press(seq: u32) -> KeyEventValueObject {
    KeyEventValueObject {
        seq,
        kind: KeyKindEnum::Press,
        at_ms: 0,
        expected: 't',
        typed: typed("t"),
        place: KeyPlaceValueObject {
            word: 0,
            position: seq,
        },
        correction: false,
    }
}

pub(crate) fn typed(text: &str) -> TypedKeyValueObject {
    TypedKeyValueObject::from_text(text).unwrap()
}

/// The seconds of the usual test.
pub(crate) const MINUTE: u16 = 60;

/// The length of that many seconds.
pub(crate) fn length(seconds: u16) -> TestLengthValueObject {
    TestLengthValueObject::from_seconds(seconds).unwrap()
}

/// The begin of a test of 60 seconds with one word.
pub(crate) fn start(word: &str) -> TestStartValueObject {
    TestStartValueObject {
        length: length(MINUTE),
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: TestWordsValueObject::new(vec![word.to_owned()]),
        practice: None,
        steps: None,
    }
}

/// The begin of practice by steps of the letter "b" whose first lines are these texts.
pub(crate) fn start_by_steps(lines: &[&str]) -> TestStartValueObject {
    let b = spot(PracticeKindEnum::Letters, "b");
    let line = |text: &&str| ladder_line(&b, LadderStepEnum::Keys, text);
    let lines = lines.iter().map(line).collect();
    let spots = vec![b.clone()];
    let steps = LadderStartValueObject {
        spots,
        lines,
        lesson: None,
    };
    TestStartValueObject {
        words: TestWordsValueObject::new(steps.words()),
        steps: Some(steps),
        ..start("")
    }
}

/// The begin of a test of 60 seconds with the words of a text, on a day.
pub(crate) fn start_of_text(day: &str, text: &str) -> TestStartValueObject {
    TestStartValueObject {
        started_at: StartTimeValueObject::from_text(&format!("{day}T08:30:00+01:00")).unwrap(),
        words: TestWordsValueObject::new(text.split(' ').map(str::to_owned).collect()),
        ..start("")
    }
}

/// The presses of a text, so many milliseconds apart. `typed` holds what was typed letter by
/// letter; `⌫` takes the letter before back.
pub(crate) fn presses(text: &str, typed: &str, gap_ms: u32) -> Vec<KeyEventValueObject> {
    let places: Vec<(char, KeyPlaceValueObject)> = text
        .split_inclusive(' ')
        .zip(0..)
        .flat_map(|(letters, word)| {
            let places = (0..).map(move |position| KeyPlaceValueObject { word, position });
            letters.chars().zip(places)
        })
        .collect();
    let mut next = 0;
    let mut keys = Vec::new();
    for (letter, seq) in typed.chars().zip(0..) {
        let back = letter == '⌫';
        next -= usize::from(back);
        let (expected, place) = places[next];
        next += usize::from(!back);
        let text = if back {
            "Backspace".to_owned()
        } else {
            letter.to_string()
        };
        keys.push(KeyEventValueObject {
            at_ms: seq * gap_ms,
            expected,
            typed: self::typed(&text),
            place,
            ..press(seq)
        });
    }
    keys
}

/// What the journal holds about a finished test.
pub(crate) fn facts_of(
    id: u64,
    start: &TestStartValueObject,
    keys: Vec<KeyEventValueObject>,
    ending: TestEndingValueObject,
) -> Vec<JournalRecordEnum> {
    let test = TestIdValueObject::from_numbers(0, id);
    let started = JournalRecordEnum::TestStarted {
        test: test.clone(),
        start: start.clone(),
    };
    let typed = keys.into_iter().map(|key| JournalRecordEnum::Key {
        test: test.clone(),
        key,
    });
    let mut facts: Vec<JournalRecordEnum> = std::iter::once(started).chain(typed).collect();
    facts.push(JournalRecordEnum::TestFinished { test, ending });
    facts
}

/// A history of one test in which "r" was often wrong.
pub(crate) fn with_a_weak_r() -> TestHistoryAggregateRoot {
    let text = "rrrrrrrrrr rrrrrrrrrr";
    let keys = presses(text, "rrrrrrrrrr xxxxxxxxxx", 1);
    let list = WordListValueObject::from_entries(["river"]).unwrap();
    let mut history = TestHistoryAggregateRoot::new(&list);
    for fact in facts_of(1, &start_of_text("2026-01-31", text), keys, WHOLE) {
        history.apply(fact);
    }
    history
}

/// The day the unit tests of the statistics run on.
pub(crate) const TODAY: Date = date(2026, 6, 30);

/// The names of the spots of a list, the weakest first.
pub(crate) fn spot_names(list: &SpotListValueObject) -> Vec<&str> {
    list.spots().iter().map(WeakSpotValueObject::name).collect()
}

/// What can be trained with a list of these words.
pub(crate) fn catalogue(words: &[&str]) -> PracticeCatalogueValueObject {
    let list = WordListValueObject::from_entries(words.iter().copied()).unwrap();
    PracticeCatalogueValueObject::from_list(&list)
}

/// The same of words with their frequencies.
pub(crate) fn catalogue_by_frequency(words: &[(&str, u64)]) -> PracticeCatalogueValueObject {
    let list = WordListValueObject::from_frequencies(words.iter().copied()).unwrap();
    PracticeCatalogueValueObject::from_list(&list)
}

/// The same of the words inside the program.
pub(crate) fn built_in() -> PracticeCatalogueValueObject {
    let words = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/words/words.txt"));
    let pairs: Vec<(&str, u64)> = words
        .lines()
        .map(|line| {
            let (word, frequency) = line.split_once('\t').unwrap();
            (word, frequency.parse().unwrap())
        })
        .collect();
    catalogue_by_frequency(&pairs)
}

/// The practice of a group without capital letters.
pub(crate) fn practice(
    kind: PracticeKindEnum,
    group: &str,
    chosen: &[&str],
) -> PracticeChoiceValueObject {
    let chosen = chosen.iter().map(|&item| item.to_owned()).collect();
    PracticeChoiceValueObject::new(kind, group.to_owned(), chosen, false).unwrap()
}

/// A test of a minute with one word.
pub(crate) fn test_of(practice: Option<PracticeChoiceValueObject>) -> TypingTestEntity {
    let words = TestWordsValueObject::new(vec!["their".to_owned()]);
    TypingTestEntity::new(
        TestIdValueObject::from_numbers(0, 1),
        length(MINUTE),
        words,
        practice,
    )
}

/// The spot of that kind and name.
pub(crate) fn spot(kind: PracticeKindEnum, name: &str) -> SpotKeyValueObject {
    SpotKeyValueObject::new(kind, name.to_owned())
}

/// A line of practice by steps with the words of a text.
pub(crate) fn ladder_line(
    spot: &SpotKeyValueObject,
    step: LadderStepEnum,
    text: &str,
) -> LadderLineValueObject {
    LadderLineValueObject {
        spot: spot.clone(),
        step,
        words: text.split(' ').map(str::to_owned).collect(),
    }
}

/// A weak combination with these samples.
pub(crate) fn weak_combination(name: &str, samples: SamplesValueObject) -> WeakSpotValueObject {
    let key = spot(PracticeKindEnum::Combinations, name);
    WeakSpotValueObject::new(key, samples, samples)
}

/// A journal that holds these facts and takes no more.
#[derive(Debug)]
pub(crate) struct Recorded(pub(crate) Vec<JournalRecordEnum>);

impl JournalRepository for Recorded {
    fn replay(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.read(show)
    }

    fn read(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.0.iter().cloned().for_each(show);
        Ok(())
    }

    fn append(&self, _records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        Ok(())
    }
}

/// A journal that holds these facts, on the day the unit tests run on.
pub(crate) fn recorded(facts: Vec<JournalRecordEnum>) -> StatisticsPorts {
    StatisticsPorts {
        journal: Arc::new(Recorded(facts)),
        today: Arc::new(Outside::default()),
    }
}

/// Counts the calls and the facts of the journal, holds the last choices of the page, takes
/// nothing while it is full, and always draws the same number.
#[derive(Debug, Default)]
pub(crate) struct Outside {
    pub(crate) calls: AtomicUsize,
    pub(crate) records: AtomicUsize,
    pub(crate) full: AtomicBool,
    page_settings: Mutex<PageSettingsValueObject>,
}

impl JournalRepository for Outside {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn read(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if self.full.load(Ordering::Relaxed) {
            return Err(JournalError {
                folder: "journal".to_owned(),
                reason: "full".to_owned(),
            });
        }
        self.records.fetch_add(records.len(), Ordering::Relaxed);
        Ok(())
    }
}

impl RandomService for Outside {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(1)
    }
}

impl TodayService for Outside {
    fn today(&self) -> Date {
        TODAY
    }
}

/// The choice of Enter at the end of a line alone.
pub(crate) const ENTER: PageSettingsChangeValueObject = PageSettingsChangeValueObject {
    enter_at_line_end: Some(true),
    keyboard: None,
    layout: None,
};

impl PageSettingsRepository for Outside {
    fn load(&self) -> PageSettingsValueObject {
        *self.page_settings.lock().unwrap()
    }

    fn change(&self, change: PageSettingsChangeValueObject) -> Result<(), PageSettingsError> {
        if self.full.load(Ordering::Relaxed) {
            return Err(PageSettingsError {
                file: "choices".to_owned(),
                reason: "full".to_owned(),
            });
        }
        let mut kept = self.page_settings.lock().unwrap();
        *kept = change.apply_to(*kept);
        Ok(())
    }
}

#[async_trait]
impl WordListRepository for Outside {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        WordListValueObject::from_entries(["their"]).ok_or_else(|| WordListError::Empty {
            file: String::new(),
        })
    }
}

/// Every port of the component to the same outside.
pub(crate) fn ports_to(outside: &Arc<Outside>) -> TypingPorts {
    TypingPorts {
        words: outside.clone(),
        journal: outside.clone(),
        random: outside.clone(),
        page_settings: outside.clone(),
        today: outside.clone(),
    }
}

/// The use cases with a list of one word.
pub(crate) fn use_cases() -> Arc<TypingUseCases> {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let ports = ports_to(&Arc::default());
    Arc::new(TypingUseCases::new(list, <_>::default(), ports))
}
