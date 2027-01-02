use super::PracticeWordRuleEnum;

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

fn words(rule: PracticeWordRuleEnum, group: &[&str], trained: &[&str]) -> Vec<String> {
    let list = owned(&["ab", "abc", "cd", "eighteen", "xyz"]);
    rule.words(&list, &owned(group), &owned(trained))
}

#[test]
fn every_word_or_only_those_with_a_trained_item() {
    assert_eq!(words(PracticeWordRuleEnum::Every, &[], &[]).len(), 5);
    assert_eq!(
        words(PracticeWordRuleEnum::Holding, &["b", "d"], &["b"]),
        ["ab", "abc"]
    );
}

#[test]
fn long_words_have_the_letters_of_their_group() {
    let long = PracticeWordRuleEnum::OfLength(8, usize::MAX);
    let short = PracticeWordRuleEnum::OfLength(0, 2);

    assert_eq!(words(long, &[], &[]), ["eighteen"]);
    assert_eq!(words(short, &[], &[]), ["ab", "cd"]);
}

#[test]
fn few_words_of_a_row_are_followed_by_those_with_the_largest_share_of_its_letters() {
    let found = words(PracticeWordRuleEnum::MadeOf, &["a", "b"], &["a", "b"]);

    assert_eq!(found, ["ab", "abc"]);
}

#[test]
fn a_hundred_words_of_a_row_need_no_others() {
    let mut list: Vec<String> = (1..=101).map(|count| "a".repeat(count)).collect();
    list.push("ab".to_owned());
    let row = owned(&["a"]);

    let found = PracticeWordRuleEnum::MadeOf.words(&list, &row, &row);

    assert_eq!(found, list[..101]);
}

#[test]
fn a_row_with_fewer_words_is_filled_up_to_a_hundred() {
    let mut list: Vec<String> = (1..=40).map(|count| "a".repeat(count)).collect();
    list.extend((1..=80).map(|count| "a".repeat(count) + "b"));
    let row = owned(&["a"]);

    let found = PracticeWordRuleEnum::MadeOf.words(&list, &row, &row);

    assert_eq!(found.len(), 100);
    assert_eq!(found[..40], list[..40]);
}

#[test]
fn a_row_offers_its_own_words_before_the_filled_up_ones() {
    let (list, row) = (owned(&["ab", "abc", "cd"]), owned(&["a", "b"]));
    let lists = |rule: PracticeWordRuleEnum| rule.word_lists(&list, &row);

    assert_eq!(
        lists(PracticeWordRuleEnum::MadeOf),
        [owned(&["ab"]), owned(&["ab", "abc"])]
    );
    assert_eq!(
        lists(PracticeWordRuleEnum::OfLength(3, 4)),
        [owned(&["abc"])]
    );
}
