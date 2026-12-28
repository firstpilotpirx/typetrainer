use super::EmbeddedWordListRepository;
use crate::core::application::word_list_repository::WordListRepository as _;

const BLOCKED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/words/blocked-words.txt"
));

const LETTERS: std::ops::RangeInclusive<usize> = 2..=12;

fn is_plain(word: &str) -> bool {
    let letters = word.chars().all(|letter| letter.is_ascii_lowercase());
    letters && (word == "a" || LETTERS.contains(&word.len()))
}

#[tokio::test]
async fn the_built_in_list_holds_5000_different_plain_words() {
    let list = EmbeddedWordListRepository.load().await.unwrap();

    assert_eq!(list.words().len(), 5000);
    let odd: Vec<&String> = list.words().iter().filter(|word| !is_plain(word)).collect();
    assert!(odd.is_empty(), "{odd:?}");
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
