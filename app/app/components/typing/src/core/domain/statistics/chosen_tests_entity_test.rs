use super::{ChosenTestsEntity, PeriodPartEnum};
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::lib_test::{WHOLE, facts_of, presses, question, start_of_text};

fn chosen() -> ChosenTestsEntity {
    ChosenTestsEntity::new(question(PeriodEnum::Day))
}

#[test]
fn a_test_is_given_back_once_at_its_end() {
    let mut tests = chosen();
    let start = start_of_text("2026-06-30", "their");
    let facts = facts_of(1, &start, presses("their", "their", 100), WHOLE);

    let twice = facts.iter().chain(&facts).cloned();
    let given: Vec<_> = twice.filter_map(|fact| tests.apply(fact)).collect();

    assert_eq!(given.len(), 1);
    assert_eq!(given[0].part, PeriodPartEnum::Now);
    assert_eq!(given[0].typed.keys().len(), 5);
    assert_eq!(given[0].ending, WHOLE);
}

#[test]
fn a_test_of_another_day_and_one_without_an_end_give_nothing() {
    let mut tests = chosen();
    let old = facts_of(
        1,
        &start_of_text("2026-06-01", "a"),
        presses("a", "a", 1),
        WHOLE,
    );
    let mut open = facts_of(
        2,
        &start_of_text("2026-06-30", "a"),
        presses("a", "a", 1),
        WHOLE,
    );
    open.pop();

    let mut given = old.into_iter().chain(open);

    assert!(given.all(|fact| tests.apply(fact).is_none()));
    assert_eq!(tests.unfinished.len(), 1);
}
