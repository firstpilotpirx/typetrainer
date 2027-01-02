use super::WordFrequenciesValueObject;

#[test]
fn a_word_has_the_frequency_it_came_with_and_one_without_it_counts_one() {
    let frequencies = WordFrequenciesValueObject::from_pairs([("the", 500), ("torque", 4)]);

    assert_eq!(frequencies.of("the"), 500);
    assert_eq!(frequencies.of("torque"), 4);
    assert_eq!(frequencies.of("river"), 1);
}

#[test]
fn a_repeated_word_keeps_its_highest_frequency_whatever_its_capitals() {
    let frequencies = WordFrequenciesValueObject::from_pairs([("us", 7), ("US", 9), ("Us", 2)]);

    assert_eq!(frequencies.of("us"), 9);
}
