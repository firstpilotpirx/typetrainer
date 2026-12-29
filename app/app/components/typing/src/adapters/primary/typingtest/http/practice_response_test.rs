use super::{PracticeGroupResponse, PracticeResponse};
use crate::lib_test::use_cases;

fn ids(groups: &[PracticeGroupResponse]) -> String {
    let ids: Vec<&str> = groups.iter().map(|group| group.id.as_str()).collect();
    ids.join(" ")
}

#[test]
fn every_kind_has_its_groups_in_the_order_to_show() {
    let cases = use_cases();

    let answer = PracticeResponse::from(cases.practice.execute());

    assert_eq!(
        ids(&answer.letters),
        "all top-row home-row bottom-row left-hand right-hand"
    );
    assert_eq!(ids(&answer.combinations), "2 3 4 5");
    assert_eq!(ids(&answer.words), "all short medium long");
    assert_eq!(ids(&answer.numbers), "all left-hand right-hand");
    assert_eq!(ids(&answer.symbols), "all punctuation brackets signs");
}
