//! Where the spots of a text are.

use std::ops::Range;

use super::spot_key_value_object::SpotKeyValueObject;
use super::vocabulary_value_object::VocabularyValueObject;
use crate::core::domain::practice::frequent_combinations_domain_service::COMBINATION_SIZES;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// A spot and its places in a word of the text.
type Stretch = (SpotKeyValueObject, Range<usize>);

/// Finds the letters, combinations, words, digits and symbols in the words of a text.
#[derive(Debug)]
pub(crate) struct SpotStretchDomainService;

impl SpotStretchDomainService {
    /// The spots of one word of a text, which can carry symbols. A combination counts only when a
    /// word of the list holds it, a word only when it is in the list.
    pub(crate) fn find(word: &str, vocabulary: &VocabularyValueObject) -> Vec<Stretch> {
        let letters: Vec<char> = word.chars().map(small).collect();
        let whole = part(&letters, 0..letters.len(), PracticeKindEnum::Words);
        let whole_known = vocabulary.has_word(&whole.0.name);
        let mut stretches = Vec::new();
        let mut from = 0;
        for run in letters.chunk_by(|one, next| one.is_alphabetic() == next.is_alphabetic()) {
            let places = from..from + run.len();
            from = places.end;
            if run.iter().all(|letter| letter.is_alphabetic()) {
                stretches.extend(in_run(&letters, places, vocabulary, whole_known));
            } else {
                stretches.extend(places.filter_map(|place| sign(&letters, place)));
            }
        }
        if whole_known {
            stretches.push(whole);
        }
        stretches
    }
}

fn small(letter: char) -> char {
    letter.to_lowercase().next().unwrap_or(letter)
}

fn part(letters: &[char], places: Range<usize>, kind: PracticeKindEnum) -> Stretch {
    let name = letters.iter().skip(places.start).take(places.len());
    (SpotKeyValueObject::new(kind, name.collect()), places)
}

/// The digit or symbol at a place.
fn sign(letters: &[char], place: usize) -> Option<Stretch> {
    let kind = match letters.get(place)? {
        digit if digit.is_ascii_digit() => PracticeKindEnum::Numbers,
        symbol if symbol.is_ascii_punctuation() => PracticeKindEnum::Symbols,
        _ => return None,
    };
    Some(part(letters, place..place + 1, kind))
}

/// The letters and combinations of a row of letters, and the row when it is a word of its own.
fn in_run(
    letters: &[char],
    run: Range<usize>,
    vocabulary: &VocabularyValueObject,
    whole_known: bool,
) -> Vec<Stretch> {
    let each = run
        .clone()
        .map(|place| part(letters, place..place + 1, PracticeKindEnum::Letters));
    let combinations = COMBINATION_SIZES.into_iter().flat_map(|size| {
        (run.start..(run.end + 1).saturating_sub(size))
            .map(move |from| part(letters, from..from + size, PracticeKindEnum::Combinations))
            .filter(|(key, _)| vocabulary.has_combination(&key.name))
    });
    let word = part(letters, run.clone(), PracticeKindEnum::Words);
    let own_word = !whole_known && vocabulary.has_word(&word.0.name);
    each.chain(combinations)
        .chain(own_word.then_some(word))
        .collect()
}

#[cfg(test)]
#[path = "spot_stretch_domain_service_test.rs"]
mod spot_stretch_domain_service_test;
