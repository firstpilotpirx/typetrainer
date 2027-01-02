use super::{FrequentCombinationsDomainService, WordFrequenciesValueObject};

fn find(words: &[&str], letters: usize) -> Vec<String> {
    let same: Vec<(&str, u64)> = words.iter().map(|&word| (word, 1)).collect();
    find_by_frequency(&same, letters)
}

fn find_by_frequency(words: &[(&str, u64)], letters: usize) -> Vec<String> {
    let list: Vec<String> = words.iter().map(|(word, _)| (*word).to_owned()).collect();
    let frequencies = WordFrequenciesValueObject::from_pairs(words.iter().copied());
    FrequentCombinationsDomainService::find(&list, &frequencies, letters)
}

#[test]
fn one_frequent_word_outweighs_two_rare_ones() {
    let found = find_by_frequency(&[("job", 3), ("jolt", 4), ("the", 90)], 2);

    assert_eq!(found, ["he", "th", "jo", "lt", "ol", "ob"]);
}

#[test]
fn a_combination_twice_in_a_word_counts_its_frequency_once() {
    let found = find_by_frequency(&[("zaza", 5), ("on", 9)], 2);

    assert_eq!(found, ["on", "az", "za"]);
}

#[test]
fn combinations_with_a_part_stand_by_frequency_too() {
    let list = ["job", "robot", "rob"].map(str::to_owned);
    let frequencies = WordFrequenciesValueObject::from_pairs([("job", 50), ("rob", 3)]);

    let found = FrequentCombinationsDomainService::holding(&list, &frequencies, 3, "ob");

    assert_eq!(found, ["job", "rob", "obo"]);
}

#[test]
fn groups_of_combinations_begin_with_the_one_most_words_hold() {
    let found = find(&["nation", "station", "nothing", "bathing"], 4);

    assert_eq!(&found[..3], ["atio", "hing", "thin"]);
    assert_eq!(found.len(), 11);
}

#[test]
fn a_word_counts_once_and_equal_ones_stand_by_the_alphabet() {
    assert_eq!(find(&["zaza", "an", "no"], 2), ["an", "az", "no", "za"]);
}

#[test]
fn only_letters_make_a_combination() {
    assert_eq!(find(&["it's", "a1b"], 2), ["it"]);
}

#[test]
fn at_most_48_combinations_are_offered() {
    let fifty = ["abcdefghijklmnopqrstuvwxyz", "zyxwvutsrqponmlkjihgfedcba"];

    assert_eq!(find(&fifty, 2).len(), 48);
}

#[test]
fn at_most_twelve_combinations_with_a_part_are_found() {
    let list: Vec<String> = ('a'..='z').map(|letter| format!("{letter}ob")).collect();
    let same = WordFrequenciesValueObject::default();

    let found = FrequentCombinationsDomainService::holding(&list, &same, 3, "ob");

    assert_eq!(found.len(), 12);
}

#[test]
fn only_combinations_with_a_part() {
    let list = ["job", "robot", "rob"].map(str::to_owned);

    let same = WordFrequenciesValueObject::default();

    let found = FrequentCombinationsDomainService::holding(&list, &same, 3, "ob");

    assert_eq!(found, ["rob", "job", "obo"]);
}

#[test]
fn a_word_shorter_than_the_combination_holds_none() {
    assert_eq!(find(&["a", "né"], 2), ["né"]);
    assert_eq!(find(&["a", "né"], 3), [""; 0]);
}
