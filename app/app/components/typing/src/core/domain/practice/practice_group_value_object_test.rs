use super::{PracticeError, PracticeGroupValueObject, PracticeKindEnum, PracticeWordRuleEnum};

fn list() -> Vec<String> {
    ["rib", "tea"].map(str::to_owned).to_vec()
}

fn letters(items: &[&str]) -> PracticeGroupValueObject {
    PracticeGroupValueObject::new(
        PracticeKindEnum::Letters,
        "some",
        items.iter().map(|&item| item.to_owned()).collect(),
        PracticeWordRuleEnum::Holding,
        &list(),
    )
}

#[test]
fn a_group_is_known_by_its_kind_and_name() {
    let group = letters(&["r"]);

    assert!(group.is(PracticeKindEnum::Letters, "some"));
    assert!(!group.is(PracticeKindEnum::Numbers, "some"));
    assert!(!group.is(PracticeKindEnum::Letters, "other"));
}

#[test]
fn chosen_letters_are_trained_instead_of_the_whole_group() {
    let group = letters(&["r", "t"]);
    let (chosen, outside) = (["t".to_owned()], ["q".to_owned()]);

    assert_eq!(group.trained(&[]).unwrap(), ["r", "t"]);
    assert_eq!(group.trained(&chosen).unwrap(), ["t"]);
    assert_eq!(group.words(&list(), &chosen).unwrap(), ["tea"]);
    assert_eq!(
        group.trained(&outside),
        Err(PracticeError::OutsideGroup {
            item: "q".to_owned(),
            group: "some".to_owned(),
        })
    );
}

#[test]
fn a_rare_combination_and_a_word_belong_to_a_group_by_their_length() {
    let group = |kind, id, rule| PracticeGroupValueObject::new(kind, id, Vec::new(), rule, &list());
    let combinations = group(
        PracticeKindEnum::Combinations,
        "2",
        PracticeWordRuleEnum::Holding,
    );
    let short = group(
        PracticeKindEnum::Words,
        "short",
        PracticeWordRuleEnum::OfLength(1, 4),
    );

    assert!(combinations.takes("xq") && !combinations.takes("xqu"));
    assert!(short.takes("tea") && !short.takes("their"));
    assert!(letters(&["r"]).takes("r") && !letters(&["r"]).takes("b"));
}

#[test]
fn group_without_words() {
    let trained = ["z".to_owned()];

    assert_eq!(
        letters(&["z"]).words(&list(), &trained),
        Err(PracticeError::NoWord)
    );
    assert_eq!(
        letters(&["r", "z"]).words(&list(), &trained),
        Err(PracticeError::NoWord)
    );
}
