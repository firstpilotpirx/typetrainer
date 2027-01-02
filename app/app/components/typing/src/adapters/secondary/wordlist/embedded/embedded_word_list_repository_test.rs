use super::{EmbeddedWordListRepository, WORDS};
use crate::core::application::word_list_repository::WordListRepository as _;

const BLOCKED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/words/blocked-words.txt"
));

const LETTERS: std::ops::RangeInclusive<usize> = 2..=14;

fn is_plain(word: &str) -> bool {
    let letters = word.chars().all(|letter| letter.is_ascii_lowercase());
    letters && (word == "a" || LETTERS.contains(&word.len()))
}

#[tokio::test]
async fn the_built_in_list_holds_15000_different_plain_words() {
    let list = EmbeddedWordListRepository.load().await.unwrap();

    assert_eq!(list.words().len(), 15_000);
    let odd: Vec<&String> = list.words().iter().filter(|word| !is_plain(word)).collect();
    assert!(odd.is_empty(), "{odd:?}");
}

#[test]
fn every_line_of_the_file_is_a_word_and_its_frequency_in_alphabetical_order() {
    let lines: Vec<(&str, u64)> = WORDS
        .lines()
        .filter_map(|line| {
            let (word, frequency) = line.split_once('\t')?;
            Some((word, frequency.parse().ok()?))
        })
        .collect();

    assert_eq!(lines.len(), WORDS.lines().count());
    assert!(lines.iter().all(|&(_, frequency)| frequency >= 1));
    assert!(lines.is_sorted_by(|(one, _), (next, _)| one < next));
}

#[tokio::test]
async fn the_built_in_words_come_with_their_frequencies() {
    let list = EmbeddedWordListRepository.load().await.unwrap();

    let [the, torque] = ["the", "torque"].map(|word| list.frequencies().of(word));
    assert!(the > torque && torque > 1, "{the} {torque}");
}

#[tokio::test]
async fn the_built_in_list_holds_no_blocked_word() {
    let list = EmbeddedWordListRepository.load().await.unwrap();

    let blocked: Vec<&str> = BLOCKED.lines().collect();
    assert!(blocked.contains(&"cunt"));
    assert!(
        !list
            .words()
            .iter()
            .any(|word| blocked.contains(&word.as_str()))
    );
}
