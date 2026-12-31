//! What a line is made of.

use crate::core::domain::practice::mistake_text_domain_service::rounds;
use crate::core::domain::random_order_domain_service::RandomOrderDomainService;

/// The most places of a line, its spaces and its end among them.
const LONGEST_LINE: usize = 44;
/// More items than a line of the shortest ones has.
pub(crate) const ITEMS: usize = 22;
/// Every item of a line holds the mistake.
const EACH: usize = 1;

/// Items in random order: the first of every so many comes from `holding`, the rest from `others`.
#[derive(Debug)]
pub(crate) struct LadderItemsValueObject {
    holding: Vec<String>,
    others: Vec<String>,
    every: usize,
}

impl LadderItemsValueObject {
    /// Only items that hold the mistake, as they stand.
    pub(crate) fn each(holding: Vec<String>) -> Self {
        Self {
            holding,
            others: Vec::new(),
            every: EACH,
        }
    }

    /// Random rounds of the items and of the others; without others the same items take their place.
    pub(crate) fn mixed(
        holding: &[String],
        others: &[String],
        every: usize,
        order: &mut RandomOrderDomainService,
    ) -> Self {
        let others = if others.is_empty() { holding } else { others };
        Self {
            holding: rounds(holding, ITEMS, order),
            others: rounds(others, ITEMS, order),
            every,
        }
    }

    /// Whether a line has room for the word.
    pub(crate) fn has_room(word: &str) -> bool {
        places(word) <= LONGEST_LINE
    }

    /// As many items as fit into a line; none follows itself while there is another.
    pub(crate) fn into_line(self) -> Vec<String> {
        let mut sources = [self.holding, self.others];
        let mut line: Vec<String> = Vec::new();
        let mut room = LONGEST_LINE;
        for place in 0..ITEMS {
            let [holding, others] = &mut sources;
            let source = if place % self.every == 0 {
                holding
            } else {
                others
            };
            let alone = source.iter().all(|item| line.last() == Some(item));
            let next = source
                .iter()
                .position(|item| places(item) <= room && (alone || line.last() != Some(item)));
            let Some(at) = next else {
                break;
            };
            let item = source.remove(at);
            room -= places(&item);
            line.push(item);
        }
        line
    }
}

fn places(word: &str) -> usize {
    word.chars().count() + 1
}

#[cfg(test)]
#[path = "ladder_items_value_object_test.rs"]
mod ladder_items_value_object_test;
