use super::FrequentCombinationsDomainService;

fn find(words: &[&str], letters: usize) -> Vec<String> {
    let list: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
    FrequentCombinationsDomainService::find(&list, letters)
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
fn only_letters_make_a_combination_and_at_most_twelve_are_offered() {
    assert_eq!(find(&["it's", "a1b"], 2), ["it"]);
    assert_eq!(find(&["abcdefghijklmnop"], 2).len(), 12);
}

#[test]
fn only_combinations_with_a_part() {
    let list = ["job", "robot", "rob"].map(str::to_owned);

    let found = FrequentCombinationsDomainService::holding(&list, 3, "ob");

    assert_eq!(found, ["rob", "job", "obo"]);
}
