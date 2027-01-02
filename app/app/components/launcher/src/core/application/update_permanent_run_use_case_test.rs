use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};

use super::UpdatePermanentRunUseCase;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::application::permanent_run_ports::PermanentRunPorts;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::lib_test::{NEW, PORT, PortMocks, now, trainer};

/// How the update ended, and how often it told that it waits.
fn updated(ports: PermanentRunPorts, port: u16) -> (Result<bool, PermanentRunError>, usize) {
    let mut waits = 0;
    let update = UpdatePermanentRunUseCase::new(ports, NEW.to_owned());
    let answer = now(update.execute(port, &mut || waits += 1));
    (answer, waits)
}

/// A Mac where someone types for this many questions, and then the new version answers.
fn typed_for(questions: usize) -> PortMocks {
    let mut mocks = PortMocks::mac(true).takes_a_program();
    mocks
        .trainers
        .expect_find()
        .times(questions)
        .return_const(Some(trainer("1.0.0", true)));
    mocks.failed_updates.expect_delete().returning(|| Ok(()));
    mocks.answers(NEW)
}

#[test]
fn does_nothing_while_the_permanent_run_is_off() {
    let ports = PortMocks::mac(false).ports();

    assert_eq!(updated(ports, PORT), (Ok(false), 0));
}

#[test]
fn needs_macos() {
    let mut mocks = PortMocks::default();
    mocks.job.expect_is_supported().return_const(false);

    assert_eq!(
        updated(mocks.ports(), PORT),
        (Err(PermanentRunError::NeedsMacos), 0)
    );
}

#[test]
fn replaces_a_trainer_nobody_types_in_at_once() {
    assert_eq!(updated(typed_for(0).ports(), PORT), (Ok(true), 0));
}

#[test]
fn waits_for_the_end_of_a_test_and_tells_it_once() {
    let ports = typed_for(45).ports();
    let clock = Arc::clone(&ports.clock);

    assert_eq!(updated(ports, PORT), (Ok(true), 1));
    assert_eq!(clock.now(), moment(45));
}

#[test]
fn waits_no_longer_than_ten_minutes() {
    let mut mocks = PortMocks::mac(true).takes_a_program();
    mocks
        .trainers
        .expect_find()
        .return_const(Some(trainer(NEW, true)));
    mocks.failed_updates.expect_delete().returning(|| Ok(()));
    let ports = mocks.ports();
    let clock = Arc::clone(&ports.clock);

    assert_eq!(updated(ports, PORT), (Ok(true), 1));
    assert_eq!(clock.now(), moment(600));
}

#[test]
fn remembers_why_the_new_version_did_not_start() {
    let mut mocks = PortMocks::mac(true).takes_a_program().answers("1.0.0");
    mocks.programs.expect_take_back().returning(|| Ok(()));
    mocks
        .failed_updates
        .expect_save()
        .withf(|failed| failed.version == NEW && failed.reason == ["no words"])
        .times(1)
        .returning(|_| Ok(()));

    let (answer, _) = updated(mocks.ports(), PORT);

    assert!(
        matches!(answer, Err(PermanentRunError::TakenBack { .. })),
        "{answer:?}"
    );
}

#[test]
fn leaves_the_old_version_when_the_changed_port_is_busy() {
    let mut mocks = PortMocks::mac(true)
        .port_is(PortUseEnum::OtherProgram)
        .answers("1.0.0");
    mocks
        .failed_updates
        .expect_save()
        .times(1)
        .returning(|_| Ok(()));

    let (answer, _) = updated(mocks.ports(), PORT + 1);

    assert_eq!(
        answer,
        Err(PermanentRunError::TakenBack {
            previous: Some("1.0.0".to_owned()),
            last_lines: vec!["port 4748 is used by another program".to_owned()],
        })
    );
}

fn moment(seconds: i64) -> Timestamp {
    Timestamp::UNIX_EPOCH + SignedDuration::from_secs(seconds)
}
