//! The text of a practice.

use super::practice_catalogue_value_object::PracticeCatalogueValueObject;
use super::practice_choice_value_object::PracticeChoiceValueObject;
use super::practice_error::PracticeError;
use super::practice_kind_enum::PracticeKindEnum;
use super::practice_number_domain_service::PracticeNumberDomainService;
use super::symbol_place_domain_service::SymbolPlaceDomainService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

/// The warm-up is this part of the text.
const WARM_UP_PART: usize = 5;
const LONGEST_WARM_UP: usize = 20;
const GROUP_LENGTH: usize = 4;
/// One of three words begins with a capital letter.
const CAPITAL_CHANCES: [bool; 3] = [true, false, false];
/// The most words one symbol takes.
const WORDS_PER_SYMBOL: usize = 2;

/// Writes texts that hold what the user trains.
#[derive(Debug)]
pub(crate) struct PracticeTextDomainService;

impl PracticeTextDomainService {
    /// A text of so many words for the choice.
    pub(crate) fn write(
        catalogue: &PracticeCatalogueValueObject,
        choice: &PracticeChoiceValueObject,
        count: usize,
        order: &mut RandomOrderDomainService,
    ) -> Result<TestWordsValueObject, PracticeError> {
        let (trained, words) = catalogue.find(choice)?;
        let mut text = Self::warm_up(choice.kind(), trained, count, order);
        match choice.kind() {
            PracticeKindEnum::Letters
            | PracticeKindEnum::Combinations
            | PracticeKindEnum::Words => {
                fill(&mut text, &words, count, order);
            }
            PracticeKindEnum::Numbers => {
                text = PracticeNumberDomainService::numbers(trained, count, order);
            }
            PracticeKindEnum::Symbols => {
                let trained = SymbolPlaceDomainService::with_pairs(trained);
                let rest = count - text.len();
                text.extend(Self::with_symbols(&trained, &words, rest, order));
            }
        }
        Ok(Self::finish(choice, text, order))
    }

    /// The begin of a text of so many words: only what is trained.
    pub(crate) fn warm_up(
        kind: PracticeKindEnum,
        trained: &[String],
        count: usize,
        order: &mut RandomOrderDomainService,
    ) -> Vec<String> {
        let size = (count / WARM_UP_PART).min(LONGEST_WARM_UP);
        match kind {
            PracticeKindEnum::Letters => groups(trained, size, order),
            PracticeKindEnum::Combinations => {
                let mut text = Vec::new();
                fill(&mut text, trained, size, order);
                text
            }
            PracticeKindEnum::Symbols => {
                groups(&SymbolPlaceDomainService::with_pairs(trained), size, order)
            }
            PracticeKindEnum::Words | PracticeKindEnum::Numbers => Vec::new(),
        }
    }

    /// Random words with one of the symbols each, where writing puts it.
    pub(crate) fn with_symbols(
        symbols: &[String],
        words: &[String],
        count: usize,
        order: &mut RandomOrderDomainService,
    ) -> Vec<String> {
        let mut plain = Vec::new();
        fill(&mut plain, words, count * WORDS_PER_SYMBOL, order);
        let mut plain = plain.into_iter();
        (0..count)
            .filter_map(|_| {
                let symbol = order.pick(symbols)?;
                Some(SymbolPlaceDomainService::place(symbol, &mut plain, order))
            })
            .collect()
    }

    /// The text with capital letters, when the choice wants them.
    pub(crate) fn finish(
        choice: &PracticeChoiceValueObject,
        mut text: Vec<String>,
        order: &mut RandomOrderDomainService,
    ) -> TestWordsValueObject {
        if choice.capitals() {
            capitalize(&mut text, order);
        }
        TestWordsValueObject::new(text)
    }
}

/// Groups of random trained letters or symbols.
fn groups(trained: &[String], count: usize, order: &mut RandomOrderDomainService) -> Vec<String> {
    let mut group = || -> String {
        (0..GROUP_LENGTH)
            .filter_map(|_| order.pick(trained).map(String::as_str))
            .collect()
    };
    (0..count).map(|_| group()).collect()
}

/// Goes on with rounds of the words until the text has so many; no word follows itself while there
/// is another.
pub(crate) fn fill(
    text: &mut Vec<String>,
    words: &[String],
    count: usize,
    order: &mut RandomOrderDomainService,
) {
    while text.len() < count && !words.is_empty() {
        let mut round = words.to_vec();
        order.shuffle(&mut round);
        if text.last() == round.first() {
            round.rotate_left(1);
        }
        text.append(&mut round);
    }
    text.truncate(count);
}

/// Lets about every third word begin with a capital letter.
pub(crate) fn capitalize(text: &mut [String], order: &mut RandomOrderDomainService) {
    for word in text {
        let mut letters = word.chars();
        if order.pick(&CAPITAL_CHANCES) == Some(&true)
            && let Some(first) = letters.next()
        {
            *word = first.to_uppercase().chain(letters).collect();
        }
    }
}

#[cfg(test)]
#[path = "practice_text_domain_service_test.rs"]
mod practice_text_domain_service_test;
