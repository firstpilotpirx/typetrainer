use super::{LadderStepEnum, LadderStepPolicy, SamplesValueObject};

const LINE: usize = 100;

/// A line of 100 places, so many of them wrong.
fn share(wrong: usize) -> SamplesValueObject {
    let mut share = SamplesValueObject::default();
    for place in 0..LINE {
        share.add(SamplesValueObject::one(place >= wrong, []));
    }
    share
}

const KEYS: LadderStepEnum = LadderStepEnum::Keys;
const COMBINATIONS: LadderStepEnum = LadderStepEnum::Combinations;
const WORDS: LadderStepEnum = LadderStepEnum::Words;
const MIXED: LadderStepEnum = LadderStepEnum::Mixed;

#[test]
fn a_line_of_the_step_leads_on_back_or_nowhere() {
    let after = |step, wrong| LadderStepPolicy::after(step, step, share(wrong));

    assert_eq!(after(KEYS, 3), Some(COMBINATIONS));
    assert_eq!(after(WORDS, 15), Some(COMBINATIONS));
    assert_eq!(after(WORDS, 7), Some(WORDS));
    assert_eq!(after(KEYS, 50), Some(KEYS));
    assert_eq!(after(MIXED, 3), None);
}

#[test]
fn exactly_96_and_90_percent() {
    let after = |wrong| LadderStepPolicy::after(WORDS, WORDS, share(wrong));

    assert_eq!([4, 5].map(after), [Some(MIXED), Some(WORDS)]);
    assert_eq!([10, 11].map(after), [Some(WORDS), Some(COMBINATIONS)]);
}

#[test]
fn a_late_line_never_takes_an_opened_step_back() {
    for wrong in [0, 7, 50] {
        let after = LadderStepPolicy::after(COMBINATIONS, KEYS, share(wrong));
        assert_eq!(after, Some(COMBINATIONS));
    }
}

#[test]
fn a_late_line_of_a_harder_step_counts_when_it_is_typed_well() {
    let after = |line, wrong| LadderStepPolicy::after(COMBINATIONS, line, share(wrong));

    assert_eq!(after(WORDS, 2), Some(MIXED));
    assert_eq!(after(WORDS, 50), Some(COMBINATIONS));
    assert_eq!(after(MIXED, 2), None);
}
