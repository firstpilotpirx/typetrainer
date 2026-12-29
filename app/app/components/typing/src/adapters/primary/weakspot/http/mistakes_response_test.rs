use super::{GroupMistakesResponse, MistakesResponse};
use crate::lib_test::use_cases;

#[test]
fn the_groups_are_those_of_practice() {
    let cases = use_cases();

    let answer = MistakesResponse::from(cases.mistakes.execute().as_slice());

    let count = |groups: &[GroupMistakesResponse]| groups.len();
    let counts = [
        count(&answer.letters),
        count(&answer.combinations),
        count(&answer.words),
        count(&answer.numbers),
        count(&answer.symbols),
    ];
    assert_eq!(counts, [6, 4, 4, 3, 4]);
    assert_eq!(answer.combinations[1].id, "3");
}
