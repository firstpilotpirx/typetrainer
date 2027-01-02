//! The words of a line.

use super::ladder_course_value_object::LadderCourseValueObject;
use super::ladder_items_value_object::{ITEMS, LadderItemsValueObject};
use super::ladder_line_value_object::LadderLineValueObject;
use super::ladder_start_value_object::LadderStartValueObject;
use super::ladder_step_enum::LadderStepEnum;
use super::lesson_mark_value_object::LessonMarkValueObject;
use crate::core::domain::practice::frequent_combinations_domain_service::FrequentCombinationsDomainService;
use crate::core::domain::practice::mistake_text_domain_service::{rounds, without};
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::practice::practice_number_domain_service::PracticeNumberDomainService;
use crate::core::domain::practice::practice_text_domain_service::{
    PracticeTextDomainService, capitalize,
};
use crate::core::domain::practice::symbol_place_domain_service::SymbolPlaceDomainService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;

/// The lines the user sees at once.
const FIRST_LINES: usize = 3;
/// The letters, digits or symbols of one group.
const GROUP_LENGTH: usize = 4;
const PAIR_LENGTH: usize = 2;
/// The letters of the first pieces of a word, and the fewest of the longer ones.
const PIECE_LENGTH: usize = 3;
const LONGER_PIECE: usize = 4;
const SHORT_NUMBERS: [usize; 1] = [2];
const LONG_NUMBERS: [usize; 2] = [3, 4];
const SHORT_WORD: usize = 4;
const EVERY_OTHER: usize = 2;
const EVERY_THIRD: usize = 3;

/// Writes the lines of practice by steps, for a lesson as its mark says.
#[derive(Debug)]
pub(crate) struct LadderTextDomainService<'a> {
    catalogue: &'a PracticeCatalogueValueObject,
    totals: &'a WeakSpotTotalsValueObject,
    lesson: Option<&'a LessonMarkValueObject>,
}

impl<'a> LadderTextDomainService<'a> {
    pub(crate) fn new(
        catalogue: &'a PracticeCatalogueValueObject,
        totals: &'a WeakSpotTotalsValueObject,
        lesson: Option<&'a LessonMarkValueObject>,
    ) -> Self {
        Self {
            catalogue,
            totals,
            lesson,
        }
    }

    /// The start with the lines the user sees at once.
    pub(crate) fn begin(
        catalogue: &PracticeCatalogueValueObject,
        totals: &WeakSpotTotalsValueObject,
        mut start: LadderStartValueObject,
        order: &mut RandomOrderDomainService,
    ) -> LadderStartValueObject {
        let lesson = start.lesson.clone();
        let text = LadderTextDomainService::new(catalogue, totals, lesson.as_ref());
        for _ in 0..FIRST_LINES {
            // WHY: without a key the length of the practice changes nothing.
            let untyped = TestLengthValueObject::of_lesson();
            let course = LadderCourseValueObject::after(&start, &[], untyped);
            start.lines.extend(text.next(&course, order));
        }
        start
    }

    /// The line of the mistake whose turn is next; `None` only without a mistake.
    pub(crate) fn next(
        &self,
        course: &LadderCourseValueObject,
        order: &mut RandomOrderDomainService,
    ) -> Option<LadderLineValueObject> {
        let (spot, step) = course.next_turn()?;
        Some(self.write(spot, step, order))
    }

    /// A line for a mistake at a step. When the word list has nothing for the step, the line
    /// holds what the step before has.
    pub(crate) fn write(
        &self,
        spot: &SpotKeyValueObject,
        step: LadderStepEnum,
        order: &mut RandomOrderDomainService,
    ) -> LadderLineValueObject {
        let list = self.words_for(spot);
        let mut made_for = step;
        let mut words = Vec::new();
        while words.is_empty() && made_for > LadderStepEnum::Keys {
            words = later_items(&list, spot, made_for, order).into_line();
            made_for = made_for.back();
        }
        if words.is_empty() {
            let first = self.first_items(&list, spot, order);
            words = LadderItemsValueObject::each(first).into_line();
        }
        if step >= LadderStepEnum::Words && self.lesson.is_some_and(|lesson| lesson.capitals) {
            capitalize(&mut words, order);
        }
        LadderLineValueObject {
            spot: spot.clone(),
            step,
            words,
        }
    }

    /// The words a line can have: in a mix those of its group, when one of them trains the
    /// mistake, otherwise the whole list.
    fn words_for(&self, spot: &SpotKeyValueObject) -> Vec<String> {
        let roomy = |list: &[String]| matching(list, |word| LadderItemsValueObject::has_room(word));
        let mix = self.lesson.and_then(|lesson| lesson.mix.as_ref());
        let lists = mix.map(|mix| self.catalogue.word_lists(spot.kind, mix));
        let mut lists = lists.iter().flatten().map(|list| roomy(list));
        lists
            .find(|list| list.iter().any(|word| trains(word, spot)))
            .unwrap_or_else(|| roomy(self.catalogue.words()))
    }

    /// The items of the first step; there always are some.
    fn first_items(
        &self,
        list: &[String],
        spot: &SpotKeyValueObject,
        order: &mut RandomOrderDomainService,
    ) -> Vec<String> {
        let name = spot.name.as_str();
        match spot.kind {
            PracticeKindEnum::Combinations => {
                let turned = name.chars().rev().collect();
                rounds(&[name.to_owned(), turned], ITEMS, order)
            }
            PracticeKindEnum::Words => rounds(&first_pieces(name), ITEMS, order),
            PracticeKindEnum::Letters | PracticeKindEnum::Numbers | PracticeKindEnum::Symbols => {
                let letter = name.chars().next().unwrap_or_default();
                let mixed_up = self.totals.mixed_up_with(letter);
                let rival = rival_of(self.catalogue, list, spot, &mixed_up, order);
                groups(name, rival, order)
            }
        }
    }
}

/// Whether the word holds what is trained; a digit and a symbol need no word of their own.
fn trains(word: &str, spot: &SpotKeyValueObject) -> bool {
    match spot.kind {
        PracticeKindEnum::Letters | PracticeKindEnum::Combinations => word.contains(&spot.name),
        PracticeKindEnum::Words => word == spot.name,
        PracticeKindEnum::Numbers | PracticeKindEnum::Symbols => true,
    }
}

/// The items of a step after the first one; none when the list has nothing for it.
fn later_items(
    list: &[String],
    spot: &SpotKeyValueObject,
    step: LadderStepEnum,
    order: &mut RandomOrderDomainService,
) -> LadderItemsValueObject {
    let name = spot.name.as_str();
    match spot.kind {
        PracticeKindEnum::Letters | PracticeKindEnum::Combinations => {
            of_letters(list, name, step, order)
        }
        PracticeKindEnum::Words => of_a_word(list, name, step, order),
        PracticeKindEnum::Numbers => of_a_digit(name, step, order),
        PracticeKindEnum::Symbols => of_a_symbol(list, name, step, order),
    }
}

fn of_letters(
    list: &[String],
    name: &str,
    step: LadderStepEnum,
    order: &mut RandomOrderDomainService,
) -> LadderItemsValueObject {
    let holds = |word: &String| word.contains(name);
    let holding = matching(list, holds);
    match step {
        LadderStepEnum::Keys | LadderStepEnum::Combinations => {
            let longer = name.chars().count() + 1;
            let found = FrequentCombinationsDomainService::holding(&holding, longer, name);
            LadderItemsValueObject::each(rounds(&found, ITEMS, order))
        }
        LadderStepEnum::Words => LadderItemsValueObject::each(rounds(&holding, ITEMS, order)),
        LadderStepEnum::Mixed => {
            LadderItemsValueObject::mixed(&holding, &without(list, holds), EVERY_OTHER, order)
        }
    }
}

fn of_a_word(
    list: &[String],
    name: &str,
    step: LadderStepEnum,
    order: &mut RandomOrderDomainService,
) -> LadderItemsValueObject {
    let is_it = |word: &String| word == name;
    let whole = matching(list, is_it);
    let others = without(list, is_it);
    match step {
        LadderStepEnum::Keys | LadderStepEnum::Combinations => {
            let letters = name.chars().count();
            let mut longer: Vec<String> = (LONGER_PIECE
                ..=letters.saturating_sub(1).max(LONGER_PIECE))
                .flat_map(|size| pieces(name, size))
                .collect();
            longer.retain(|piece| LadderItemsValueObject::has_room(piece));
            LadderItemsValueObject::each(rounds(&longer, ITEMS, order))
        }
        LadderStepEnum::Words => {
            let near = words_near(name, &others).unwrap_or(others);
            LadderItemsValueObject::mixed(&whole, &near, EVERY_OTHER, order)
        }
        LadderStepEnum::Mixed => LadderItemsValueObject::mixed(&whole, &others, EVERY_THIRD, order),
    }
}

/// The words that share a piece of 3 letters with the word, or else one of 2.
fn words_near(name: &str, others: &[String]) -> Option<Vec<String>> {
    let sizes = [PIECE_LENGTH, PAIR_LENGTH].into_iter();
    let mut near = sizes.map(|size| {
        let parts = pieces(name, size);
        let shares = |word: &String| parts.iter().any(|part| word.contains(part.as_str()));
        matching(others, shares)
    });
    near.find(|words| !words.is_empty())
}

fn of_a_digit(
    name: &str,
    step: LadderStepEnum,
    order: &mut RandomOrderDomainService,
) -> LadderItemsValueObject {
    let lengths: &[usize] = match step {
        LadderStepEnum::Keys | LadderStepEnum::Combinations => &SHORT_NUMBERS,
        LadderStepEnum::Words => &LONG_NUMBERS,
        LadderStepEnum::Mixed => {
            let held: Vec<String> = (0..ITEMS)
                .map(|_| PracticeNumberDomainService::number_with(name, order))
                .collect();
            let digits = without(&PracticeNumberDomainService::digits(), |digit| {
                digit == name
            });
            let others = PracticeNumberDomainService::numbers(&digits, ITEMS, order);
            return LadderItemsValueObject::mixed(&held, &others, EVERY_OTHER, order);
        }
    };
    let numbers = (0..ITEMS).map(|_| PracticeNumberDomainService::number_of(name, lengths, order));
    LadderItemsValueObject::each(numbers.collect())
}

fn of_a_symbol(
    list: &[String],
    name: &str,
    step: LadderStepEnum,
    order: &mut RandomOrderDomainService,
) -> LadderItemsValueObject {
    let plain = without(list, |word| word.contains(name));
    let mut carry = |words: &[String]| {
        PracticeTextDomainService::with_symbols(&[name.to_owned()], words, ITEMS, order)
    };
    match step {
        LadderStepEnum::Keys | LadderStepEnum::Combinations => {
            let short = without(&plain, |word| word.chars().count() > SHORT_WORD);
            LadderItemsValueObject::each(carry(&short))
        }
        LadderStepEnum::Words => LadderItemsValueObject::each(carry(&plain)),
        LadderStepEnum::Mixed => {
            let carried = carry(&plain);
            LadderItemsValueObject::mixed(&carried, &plain, EVERY_OTHER, order)
        }
    }
}

/// Groups that each hold the letter, digit or symbol and its rival, a bracket as a whole pair.
fn groups(name: &str, rival: Option<String>, order: &mut RandomOrderDomainService) -> Vec<String> {
    let of_a_group = [name.to_owned()].into_iter().chain(rival);
    let both: Vec<String> = of_a_group
        .map(|sign| SymbolPlaceDomainService::whole(&sign))
        .collect();
    let mut group = || {
        let mut signs = both.clone();
        while signs.concat().chars().count() < GROUP_LENGTH {
            signs.extend(order.pick(&both).cloned());
        }
        order.shuffle(&mut signs);
        signs.concat()
    };
    (0..ITEMS).map(|_| group()).collect()
}

/// What stands beside the mistake in its groups: the one it is most often mixed up with, or else
/// a frequent letter, or any other digit or symbol.
fn rival_of(
    catalogue: &PracticeCatalogueValueObject,
    list: &[String],
    spot: &SpotKeyValueObject,
    mixed_up: &[char],
    order: &mut RandomOrderDomainService,
) -> Option<String> {
    let is_letter = spot.kind == PracticeKindEnum::Letters;
    let own = SymbolPlaceDomainService::whole(&spot.name);
    let is_other = |sign: &String| SymbolPlaceDomainService::whole(sign) != own;
    let is_held =
        |sign: &String| !is_letter || list.iter().any(|word| word.contains(sign.as_str()));
    let known = matching(catalogue.signs(spot.kind), |sign| {
        is_other(sign) && is_held(sign)
    });
    let mut mixed_up = mixed_up.iter().map(char::to_string);
    let frequent = || {
        let letters = FrequentCombinationsDomainService::find(list, 1);
        letters.into_iter().filter(|_| is_letter).find(is_other)
    };
    mixed_up
        .find(|sign| known.contains(sign))
        .or_else(frequent)
        .or_else(|| order.pick(&known).cloned())
}

fn matching(items: &[String], matches: impl Fn(&String) -> bool) -> Vec<String> {
    items.iter().filter(|item| matches(item)).cloned().collect()
}

/// The pieces of 3 letters; a shorter word is its own piece.
fn first_pieces(word: &str) -> Vec<String> {
    let found = pieces(word, PIECE_LENGTH);
    if found.is_empty() {
        vec![word.to_owned()]
    } else {
        found
    }
}

/// Every row of so many letters in the word.
fn pieces(word: &str, size: usize) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    letters
        .windows(size)
        .map(|piece| piece.iter().collect())
        .collect()
}

#[cfg(test)]
#[path = "ladder_text_domain_service_test.rs"]
mod ladder_text_domain_service_test;
