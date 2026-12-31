use super::{RandomOrderDomainService, SymbolPlaceDomainService};

fn place(symbol: &str) -> String {
    let mut words = ["one", "two"].map(str::to_owned).into_iter();
    SymbolPlaceDomainService::place(symbol, &mut words, &mut RandomOrderDomainService::new(1))
}

#[test]
fn marks_follow_a_word_and_pairs_stand_around_it() {
    assert_eq!([".", "?"].map(place), ["one.", "one?"]);
    assert_eq!(["(", "]", "\""].map(place), ["(one)", "[one]", "\"one\""]);
}

#[test]
fn signs_stand_between_words_or_beside_a_number() {
    let is_number = |text: &str| !text.is_empty() && text.chars().all(|held| held.is_ascii_digit());

    assert_eq!(
        ["-", "@", "\\"].map(place),
        ["one-two", "one@two", "one\\two"]
    );
    assert!(place("#").strip_prefix('#').is_some_and(is_number));
    assert!(place("%").strip_suffix('%').is_some_and(is_number));
}

#[test]
fn a_chosen_bracket_brings_its_pair_once() {
    let whole = |symbols: &[&str]| {
        let symbols: Vec<String> = symbols.iter().map(|&symbol| symbol.to_owned()).collect();
        SymbolPlaceDomainService::with_pairs(&symbols)
    };

    assert_eq!(whole(&[")", "."]), [")", ".", "("]);
    assert_eq!(whole(&["(", ")", "'"]), ["(", ")", "'"]);
}

#[test]
fn a_half_of_a_pair_becomes_whole() {
    let whole = ["{", "}", "\"", "@"].map(SymbolPlaceDomainService::whole);

    assert_eq!(whole, ["{}", "{}", "\"\"", "@"]);
}
