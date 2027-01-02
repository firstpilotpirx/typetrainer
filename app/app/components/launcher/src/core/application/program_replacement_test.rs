use mockall::Sequence;

use super::ProgramReplacement;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::lib_test::{NEW, PORT, PortMocks, now, trainer};

fn replaced(mocks: PortMocks, on: bool) -> Result<(), PermanentRunError> {
    now(ProgramReplacement::new(mocks.ports(), NEW.to_owned()).execute(PORT, on))
}

fn lines() -> Vec<String> {
    vec!["no words".to_owned()]
}

#[test]
fn a_new_version_that_answers_ends_the_failed_update() {
    let mut mocks = PortMocks::mac(true).takes_a_program().answers(NEW);
    mocks
        .failed_updates
        .expect_delete()
        .times(1)
        .returning(|| Ok(()));

    assert_eq!(replaced(mocks, true), Ok(()));
}

/// The looks for an answer before the one that comes 15 seconds after the start.
const LOOKS_BEFORE_THE_LAST: usize = 60;

#[test]
fn a_start_may_take_fifteen_seconds() {
    let mut mocks = PortMocks::mac(true).takes_a_program();
    mocks
        .trainers
        .expect_find()
        .times(LOOKS_BEFORE_THE_LAST)
        .return_const(None);
    mocks
        .trainers
        .expect_find()
        .return_const(Some(trainer(NEW, false)));
    mocks.failed_updates.expect_delete().returning(|| Ok(()));

    assert_eq!(replaced(mocks, true), Ok(()));
}

#[test]
fn the_previous_version_comes_back_when_the_new_one_does_not_answer() {
    let mut mocks = PortMocks::mac(true).takes_a_program().answers("1.0.0");
    mocks
        .programs
        .expect_take_back()
        .times(1)
        .returning(|| Ok(()));

    assert_eq!(
        replaced(mocks, true),
        Err(PermanentRunError::TakenBack {
            previous: Some("1.0.0".to_owned()),
            last_lines: lines(),
        })
    );
}

#[test]
fn a_previous_version_that_is_silent_too_is_told() {
    let mut mocks = PortMocks::mac(true).takes_a_program();
    mocks.trainers.expect_find().return_const(None);
    mocks
        .programs
        .expect_take_back()
        .returning(|| Err(PermanentRunError::Refused("none is kept".to_owned())));

    let Err(PermanentRunError::TakenBack {
        previous,
        last_lines,
    }) = replaced(mocks, true)
    else {
        panic!("the previous version is looked for");
    };

    assert_eq!(previous, None);
    assert_eq!(last_lines, ["no words", "none is kept"]);
}

#[test]
fn a_first_start_that_fails_leaves_nothing() {
    let mut mocks = PortMocks::mac(false);
    let mut order = Sequence::new();
    let (programs, job) = (&mut mocks.programs, &mut mocks.job);
    programs.expect_install().returning(|| Ok(()));
    job.expect_stop()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));
    job.expect_start()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));
    job.expect_stop()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));
    programs
        .expect_delete()
        .times(1)
        .in_sequence(&mut order)
        .returning(|| Ok(()));
    mocks.log.expect_empty().returning(|| Ok(()));
    mocks.log.expect_last_lines().returning(lines);
    mocks
        .trainers
        .expect_find()
        .times(LOOKS_BEFORE_THE_LAST + 1)
        .return_const(None);

    assert_eq!(
        replaced(mocks, false),
        Err(PermanentRunError::NotStarted {
            last_lines: lines()
        })
    );
}

/// A first start whose job and output a test gives.
fn first_start() -> PortMocks {
    let mut mocks = PortMocks::mac(false);
    mocks.programs.expect_install().returning(|| Ok(()));
    mocks.programs.expect_delete().returning(|| Ok(()));
    mocks.job.expect_stop().returning(|| Ok(()));
    mocks.log.expect_empty().returning(|| Ok(()));
    mocks
}

#[test]
fn a_start_the_system_refuses_says_why() {
    let mut mocks = first_start();
    mocks
        .job
        .expect_start()
        .returning(|| Err(PermanentRunError::Refused("refused".to_owned())));

    assert_eq!(
        replaced(mocks, false),
        Err(PermanentRunError::NotStarted {
            last_lines: vec!["refused".to_owned()]
        })
    );
}

#[test]
fn a_start_that_printed_nothing_is_still_told() {
    let mut mocks = first_start();
    mocks.job.expect_start().returning(|| Ok(()));
    mocks.log.expect_last_lines().returning(Vec::new);
    mocks.trainers.expect_find().return_const(None);

    assert_eq!(
        replaced(mocks, false),
        Err(PermanentRunError::NotStarted {
            last_lines: vec!["it did not answer in 15 seconds".to_owned()]
        })
    );
}

#[test]
fn a_program_that_cannot_be_copied_leaves_the_running_one() {
    let mut mocks = PortMocks::mac(true);
    let refused = PermanentRunError::Refused("disk full".to_owned());
    let answer = refused.clone();
    mocks
        .programs
        .expect_install()
        .return_once(move || Err(answer));

    assert_eq!(replaced(mocks, true), Err(refused));
}
