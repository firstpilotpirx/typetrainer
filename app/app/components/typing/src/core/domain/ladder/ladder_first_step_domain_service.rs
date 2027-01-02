//! The first step: what is trained alone or beside the key it is mixed up with.

use super::ladder_items_value_object::ITEMS;
use crate::core::domain::practice::frequent_combinations_domain_service::FrequentCombinationsDomainService;
use crate::core::domain::practice::mistake_text_domain_service::{matching, rounds};
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::practice::symbol_place_domain_service::SymbolPlaceDomainService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::core::domain::weakspot::weak_spot_totals_value_object::WeakSpotTotalsValueObject;

/// The letters, digits or symbols of one group.
const GROUP_LENGTH: usize = 4;
/// The letters of the first pieces of a word.
pub(super) const PIECE_LENGTH: usize = 3;

/// Writes the items of the step "Keys".
#[derive(Debug)]
pub(crate) struct LadderFirstStepDomainService<'a> {
    catalogue: &'a PracticeCatalogueValueObject,
    totals: &'a WeakSpotTotalsValueObject,
}

impl<'a> LadderFirstStepDomainService<'a> {
    pub(crate) fn new(
        catalogue: &'a PracticeCatalogueValueObject,
        totals: &'a WeakSpotTotalsValueObject,
    ) -> Self {
        Self { catalogue, totals }
    }

    /// The items; there always are some.
    pub(crate) fn items(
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
        let frequencies = catalogue.frequencies();
        let letters = FrequentCombinationsDomainService::holding(list, frequencies, 1, "");
        letters.into_iter().filter(|_| is_letter).find(is_other)
    };
    mixed_up
        .find(|sign| known.contains(sign))
        .or_else(frequent)
        .or_else(|| order.pick(&known).cloned())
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
pub(super) fn pieces(word: &str, size: usize) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    letters
        .windows(size)
        .map(|piece| piece.iter().collect())
        .collect()
}

#[cfg(test)]
#[path = "ladder_first_step_domain_service_test.rs"]
mod ladder_first_step_domain_service_test;
