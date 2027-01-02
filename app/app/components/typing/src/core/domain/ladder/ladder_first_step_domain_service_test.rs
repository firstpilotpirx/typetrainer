use super::{
    LadderFirstStepDomainService, PracticeKindEnum, RandomOrderDomainService,
    WeakSpotTotalsValueObject,
};
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::{catalogue, spot};

const WORDS: [&str; 6] = ["river", "nine", "seven", "the", "each", "table"];
/// How many texts show what random order can do.
const SEEDS: u64 = 30;

/// The first items of a user who mixed up nothing yet.
fn first_items(kind: PracticeKindEnum, name: &str, seed: u64) -> Vec<String> {
    let totals = WeakSpotTotalsValueObject::new(&WordListValueObject::from_entries(WORDS).unwrap());
    let catalogue = catalogue(&WORDS);
    let mut order = RandomOrderDomainService::new(seed);
    let first = LadderFirstStepDomainService::new(&catalogue, &totals);
    first.items(catalogue.words(), &spot(kind, name), &mut order)
}

#[test]
fn a_letter_never_mixed_up_comes_with_a_frequent_one() {
    for group in first_items(PracticeKindEnum::Letters, "v", 1) {
        assert!(group.contains('v') && group.contains('e'), "{group}");
        assert!(group.chars().all(|letter| "ve".contains(letter)), "{group}");
    }
}

#[test]
fn the_letter_beside_a_new_one_is_the_most_frequent_in_text() {
    let words = [("river", 1), ("seven", 1), ("it", 90)];
    let list = WordListValueObject::from_frequencies(words).unwrap();
    let catalogue = PracticeCatalogueValueObject::from_list(&list);
    let totals = WeakSpotTotalsValueObject::new(&list);
    let mut order = RandomOrderDomainService::new(1);

    let groups = LadderFirstStepDomainService::new(&catalogue, &totals).items(
        catalogue.words(),
        &spot(PracticeKindEnum::Letters, "v"),
        &mut order,
    );

    assert!(groups.iter().all(|group| group.contains('i')), "{groups:?}");
}

#[test]
fn both_halves_of_a_bracket_come_as_one_pair() {
    for name in ["}", "\"", "-"] {
        for seed in 0..SEEDS {
            let groups = first_items(PracticeKindEnum::Symbols, name, seed);
            let text = groups.concat();
            assert_eq!(text.matches('{').count(), text.matches("{}").count());
            assert!(groups.iter().all(|group| group.contains(name)));
        }
    }
}

#[test]
fn a_short_word_is_its_own_piece() {
    let pieces = first_items(PracticeKindEnum::Words, "of", 1);

    assert!(!pieces.is_empty() && pieces.iter().all(|piece| piece == "of"));
}
