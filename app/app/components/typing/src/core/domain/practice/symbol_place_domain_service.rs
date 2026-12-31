//! Where writing puts a symbol.

use super::practice_number_domain_service::PracticeNumberDomainService;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;

const PAIRS: [(&str, &str); 7] = [
    ("(", ")"),
    ("[", "]"),
    ("{", "}"),
    ("<", ">"),
    ("'", "'"),
    ("\"", "\""),
    ("`", "`"),
];
const AFTER_WORD: &str = ".,;:!?";
const BEFORE_NUMBER: &str = "#$~";
const AFTER_NUMBER: &str = "%";
const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// Puts a symbol where it stands in real writing.
#[derive(Debug)]
pub(crate) struct SymbolPlaceDomainService;

impl SymbolPlaceDomainService {
    /// The symbols with the other half of every bracket.
    pub(crate) fn with_pairs(symbols: &[String]) -> Vec<String> {
        let mut whole = symbols.to_vec();
        let halves = symbols.iter().filter_map(|symbol| pair_of(symbol));
        for half in halves.flat_map(|(open, close)| [open, close]) {
            if !whole.iter().any(|held| held == half) {
                whole.push(half.to_owned());
            }
        }
        whole
    }

    /// The symbol, a bracket or quote with its other half.
    pub(crate) fn whole(symbol: &str) -> String {
        pair_of(symbol).map_or_else(
            || symbol.to_owned(),
            |(open, close)| format!("{open}{close}"),
        )
    }

    /// The symbol after, around or between the next words, or beside a number.
    pub(crate) fn place(
        symbol: &str,
        words: &mut impl Iterator<Item = String>,
        order: &mut RandomOrderDomainService,
    ) -> String {
        let mut word = || words.next().unwrap_or_default();
        if let Some((open, close)) = pair_of(symbol) {
            format!("{open}{}{close}", word())
        } else if AFTER_WORD.contains(symbol) {
            format!("{}{symbol}", word())
        } else if BEFORE_NUMBER.contains(symbol) {
            format!(
                "{symbol}{}",
                PracticeNumberDomainService::number(&DIGITS, order)
            )
        } else if AFTER_NUMBER.contains(symbol) {
            format!(
                "{}{symbol}",
                PracticeNumberDomainService::number(&DIGITS, order)
            )
        } else {
            format!("{}{symbol}{}", word(), word())
        }
    }
}

fn pair_of(symbol: &str) -> Option<(&'static str, &'static str)> {
    PAIRS
        .into_iter()
        .find(|&(open, close)| open == symbol || close == symbol)
}

#[cfg(test)]
#[path = "symbol_place_domain_service_test.rs"]
mod symbol_place_domain_service_test;
