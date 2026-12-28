use super::RandomOrderDomainService;

const FIRST: usize = 100;
const LAST: usize = 199;

fn sorted_words() -> Vec<String> {
    (FIRST..=LAST)
        .map(|number| format!("word{number}"))
        .collect()
}

fn shuffled(seed: u64) -> Vec<String> {
    let mut words = sorted_words();
    RandomOrderDomainService::new(seed).shuffle(&mut words);
    words
}

#[test]
fn a_shuffle_keeps_every_word_and_changes_the_order() {
    let mut words = shuffled(7);

    assert_ne!(words, sorted_words());
    words.sort();
    assert_eq!(words, sorted_words());
}

#[test]
fn another_number_gives_another_order() {
    assert_eq!(shuffled(7), shuffled(7));
    assert_ne!(shuffled(7), shuffled(8));
}
