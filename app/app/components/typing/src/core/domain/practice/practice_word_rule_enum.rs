//! Which words of the list belong to a practice.

/// How many words a row or a hand gets at least, when the list has so many.
const FEWEST_WORDS: usize = 100;

/// The rule a group finds its words by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PracticeWordRuleEnum {
    /// Any word will do.
    Every,
    /// Words that hold a trained item.
    Holding,
    /// Words with a trained item that are made of the letters of the group only; when these are
    /// few, the words with the largest share of its letters too.
    MadeOf,
    /// Words of so many letters: the fewest and the most.
    OfLength(usize, usize),
}

impl PracticeWordRuleEnum {
    /// The words of an alphabetical list for the trained items of a group.
    pub(crate) fn words(
        self,
        list: &[String],
        group: &[String],
        trained: &[String],
    ) -> Vec<String> {
        let holding = list
            .iter()
            .filter(|word| trained.iter().any(|item| word.contains(item.as_str())));
        match self {
            Self::Every => list.to_vec(),
            Self::Holding => holding.cloned().collect(),
            Self::MadeOf => made_of(&group.concat(), holding),
            Self::OfLength(fewest, most) => list
                .iter()
                .filter(|word| (fewest..=most).contains(&word.chars().count()))
                .cloned()
                .collect(),
        }
    }

    /// The lists to look for a word of the whole group in, the closest to the group first.
    pub(crate) fn word_lists(self, list: &[String], group: &[String]) -> Vec<Vec<String>> {
        let found = self.words(list, group, group);
        match self {
            Self::MadeOf => {
                let letters = group.concat();
                let is_pure = |word: &&String| word.chars().all(|held| letters.contains(held));
                vec![found.iter().filter(is_pure).cloned().collect(), found]
            }
            Self::Every | Self::Holding | Self::OfLength(..) => vec![found],
        }
    }
}

fn made_of<'a>(letters: &str, words: impl Iterator<Item = &'a String>) -> Vec<String> {
    let mut ranked: Vec<(usize, usize, &String)> = words
        .map(|word| {
            let own = word.chars().filter(|&held| letters.contains(held)).count();
            (own, word.chars().count(), word)
        })
        .collect();
    ranked.sort_by(|(own, all, _), (other_own, other_all, _)| {
        (other_own * all).cmp(&(own * other_all))
    });
    let pure = ranked.iter().filter(|(own, all, _)| own == all).count();
    ranked.truncate(pure.max(FEWEST_WORDS));
    ranked
        .into_iter()
        .map(|(_, _, word)| word.clone())
        .collect()
}

#[cfg(test)]
#[path = "practice_word_rule_enum_test.rs"]
mod practice_word_rule_enum_test;
