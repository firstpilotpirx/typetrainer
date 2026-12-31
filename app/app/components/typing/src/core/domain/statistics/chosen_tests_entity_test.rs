use super::{
    ChosenTestsEntity, JournalRecordEnum, PeriodPartEnum, StatisticsQuestionValueObject,
    TestIdValueObject,
};
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::lib_test::{
    WHOLE, facts_of, ladder_line, presses, question, spot, start_by_steps, start_of_text,
};
use crate::{LadderStepEnum, PracticeKindEnum, TestStartValueObject};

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

#[test]
fn a_test_is_given_back_with_the_lines_that_were_added() {
    let mut tests = ChosenTestsEntity::new(StatisticsQuestionValueObject {
        of: StatisticsKindEnum::Practice,
        ..question(PeriodEnum::Day)
    });
    let start = TestStartValueObject {
        started_at: start_of_text("2026-06-30", "").started_at,
        ..start_by_steps(&["bnbn"])
    };
    let b = spot(PracticeKindEnum::Letters, "b");
    let added = JournalRecordEnum::LineAdded {
        test: TestIdValueObject::from_numbers(0, 1),
        line: ladder_line(&b, LadderStepEnum::Words, "job"),
    };
    let mut facts = facts_of(1, &start, Vec::new(), WHOLE);
    facts.insert(1, added);

    let given = facts.into_iter().find_map(|fact| tests.apply(fact));

    let typed = given.unwrap().typed;
    assert_eq!(typed.start().words.words(), ["bnbn", "job"]);
}
