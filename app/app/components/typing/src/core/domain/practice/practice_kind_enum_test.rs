use super::PracticeKindEnum;

#[test]
fn no_capitals_for_numbers_and_symbols() {
    use PracticeKindEnum::{Combinations, Letters, Numbers, Symbols, Words};

    assert!(
        [Letters, Combinations, Words]
            .iter()
            .all(|kind| kind.has_capitals())
    );
    assert!(![Numbers, Symbols].iter().any(|kind| kind.has_capitals()));
}
