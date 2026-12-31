use super::{LadderLineValueObject, LineShareDomainService, SamplesValueObject};
use crate::core::domain::ladder::ladder_step_enum::LadderStepEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::{MINUTE, ladder_line, length, presses, spot};

const GAP_MS: u32 = 10;

fn lines(texts: &[&str]) -> Vec<LadderLineValueObject> {
    let of_b = spot(PracticeKindEnum::Letters, "b");
    let line = |text: &&str| ladder_line(&of_b, LadderStepEnum::Keys, text);
    texts.iter().map(line).collect()
}

/// The right and all counted places of every finished line.
fn count(texts: &[&str], typed: &str) -> Vec<(u32, u32)> {
    let text = texts.join(" ") + " ";
    let keys = presses(&text, typed, GAP_MS);
    let shares = LineShareDomainService::count(&lines(texts), &keys, length(MINUTE));
    let numbers = |share: SamplesValueObject| (share.all() - share.mistakes(), share.all());
    shares.into_iter().map(numbers).collect()
}

/// A word of 39 letters: a line of 40 places.
const WORD: &str = "abcdefghijabcdefghijabcdefghijabcdefghi";

#[test]
fn corrected_letters_were_not_right_at_the_first_try() {
    let typed = format!("x⌫{}x⌫{} ", &WORD[..20], &WORD[20..]);

    assert_eq!(count(&[WORD], &typed), [(38, 40)]);
}

#[test]
fn a_skipped_letter_is_one_mistake() {
    let (before, after) = WORD.split_at(20);
    let skipped = &after[1..6];
    let typed = format!("{before}{skipped}⌫⌫⌫⌫⌫{after} ");

    let shares = count(&[WORD], &typed);

    assert_eq!(shares, [(35, 36)]);
}

#[test]
fn a_backspace_or_a_right_letter_ends_the_row_of_wrong_ones() {
    assert_eq!(count(&["abcd"], "xx⌫⌫axcd "), [(3, 4)]);
    assert_eq!(count(&["abcd"], "xbxd "), [(3, 5)]);
}

#[test]
fn only_a_line_whose_end_was_typed_is_finished() {
    assert_eq!(count(&["ab", "cd"], "ab"), []);
    assert_eq!(count(&["ab", "cd"], "ab cd"), [(3, 3)]);
    assert_eq!(count(&["ab", "cd"], "ab cdx"), [(3, 3), (2, 3)]);
}

#[test]
fn a_row_of_wrong_letters_is_a_mistake_in_every_line_it_reaches() {
    assert_eq!(count(&["ab", "cd"], "abxxxx"), [(2, 3), (0, 1)]);
}

#[test]
fn what_is_changed_later_leaves_the_share_alone() {
    assert_eq!(count(&["ab", "cd"], "ab ⌫⌫x cd"), [(3, 3)]);
}

#[test]
fn keys_after_the_time_do_not_finish_a_line() {
    let late = presses("ab ", "ab ", u32::from(MINUTE) * 1_000);

    let shares = LineShareDomainService::count(&lines(&["ab"]), &late, length(MINUTE));

    assert_eq!(shares, []);
}
