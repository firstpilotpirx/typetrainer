//! The text of a practice by mistakes.

use std::iter::repeat_n;

use super::practice_catalogue_value_object::PracticeCatalogueValueObject;
use super::practice_choice_value_object::PracticeChoiceValueObject;
use super::practice_error::PracticeError;
use super::practice_kind_enum::PracticeKindEnum;
use super::practice_number_domain_service::PracticeNumberDomainService;
use super::practice_text_domain_service::{PracticeTextDomainService, fill};
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

/// How often the worst mistakes come beside every other one.
const CHANCES: [usize; 3] = [3, 2, 1];
/// The most ordinary words one pair of words looks at.
const ORDINARY_PER_PAIR: usize = 2;

/// Writes texts in which every other word holds a mistake of the user.
#[derive(Debug)]
pub(crate) struct MistakeTextDomainService;

impl MistakeTextDomainService {
    /// A text of so many words for the mistakes the choice names, the worst first.
    pub(crate) fn write(
        catalogue: &PracticeCatalogueValueObject,
        choice: &PracticeChoiceValueObject,
        count: usize,
        order: &mut RandomOrderDomainService,
    ) -> Result<TestWordsValueObject, PracticeError> {
        let list = catalogue.words_with(choice)?;
        let spots = choice.chosen();
        let mut text = PracticeTextDomainService::warm_up(choice.kind(), spots, count, order);
        let pairs = (count - text.len()).div_ceil(2);
        let holding = spots
            .iter()
            .map(|spot| holding(choice.kind(), spot, list, pairs, order).into_iter())
            .collect();
        let ordinary = ordinary(choice, list, pairs * ORDINARY_PER_PAIR, order);
        weave(&mut text, holding, ordinary, pairs, order);
        text.truncate(count);
        Ok(PracticeTextDomainService::finish(choice, text, order))
    }
}

/// So many words or numbers with the spot.
fn holding(
    kind: PracticeKindEnum,
    spot: &str,
    list: &[String],
    count: usize,
    order: &mut RandomOrderDomainService,
) -> Vec<String> {
    match kind {
        PracticeKindEnum::Letters | PracticeKindEnum::Combinations => {
            let held = list.iter().filter(|word| word.contains(spot));
            let held: Vec<String> = held.cloned().collect();
            rounds(&held, count, order)
        }
        PracticeKindEnum::Words => vec![spot.to_owned(); count],
        PracticeKindEnum::Numbers => (0..count)
            .map(|_| PracticeNumberDomainService::number_with(spot, order))
            .collect(),
        PracticeKindEnum::Symbols => {
            let plain = without(list, |word| word.contains(spot));
            let spot = [spot.to_owned()];
            PracticeTextDomainService::with_symbols(&spot, &plain, count, order)
        }
    }
}

/// So many words or numbers without any spot; when there is none, any will do.
fn ordinary(
    choice: &PracticeChoiceValueObject,
    list: &[String],
    count: usize,
    order: &mut RandomOrderDomainService,
) -> Vec<String> {
    let spots = choice.chosen();
    match choice.kind() {
        PracticeKindEnum::Words => {
            rounds(&without(list, |word| spots.contains(word)), count, order)
        }
        PracticeKindEnum::Numbers => {
            let digits = PracticeNumberDomainService::digits();
            let others = without(&digits, |digit| spots.contains(digit));
            PracticeNumberDomainService::numbers(&others, count, order)
        }
        PracticeKindEnum::Letters | PracticeKindEnum::Combinations | PracticeKindEnum::Symbols => {
            let holds = |word: &String| spots.iter().any(|spot| word.contains(spot.as_str()));
            rounds(&without(list, holds), count, order)
        }
    }
}

/// The items that do not match, or all when every one does.
pub(crate) fn without(items: &[String], matches: impl Fn(&String) -> bool) -> Vec<String> {
    let rest: Vec<String> = items
        .iter()
        .filter(|item| !matches(item))
        .cloned()
        .collect();
    if rest.is_empty() {
        items.to_vec()
    } else {
        rest
    }
}

/// So many of the words, in random rounds.
pub(crate) fn rounds(
    words: &[String],
    count: usize,
    order: &mut RandomOrderDomainService,
) -> Vec<String> {
    let mut text = Vec::with_capacity(count);
    fill(&mut text, words, count, order);
    text
}

/// Adds pairs of a word with a spot and an ordinary one, in random order; a pair is turned when a
/// word would follow itself.
fn weave(
    text: &mut Vec<String>,
    mut holding: Vec<impl Iterator<Item = String>>,
    ordinary: Vec<String>,
    pairs: usize,
    order: &mut RandomOrderDomainService,
) {
    let chance = |spot: usize| CHANCES.get(spot).copied().unwrap_or(1);
    let chances: Vec<usize> = (0..holding.len())
        .flat_map(|spot| repeat_n(spot, chance(spot)))
        .collect();
    let mut ordinary = ordinary.into_iter();
    for _ in 0..pairs {
        let drawn = order.pick(&chances).and_then(|&spot| holding.get_mut(spot));
        let Some(with) = drawn.and_then(Iterator::next) else {
            return;
        };
        let plain = ordinary.find(|word| *word != with);
        let mut pair = [plain.unwrap_or_else(|| with.clone()), with];
        order.shuffle(&mut pair);
        if text.last() == pair.first() {
            pair.reverse();
        }
        text.extend(pair);
    }
}

/// The items that match.
pub(crate) fn matching(items: &[String], matches: impl Fn(&String) -> bool) -> Vec<String> {
    items.iter().filter(|item| matches(item)).cloned().collect()
}

#[cfg(test)]
#[path = "mistake_text_domain_service_test.rs"]
mod mistake_text_domain_service_test;
