use super::TurnOnUseCase;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::lib_test::{NEW, PORT, PortMocks, now};

fn turned_on(mocks: PortMocks, port: u16) -> Result<(), PermanentRunError> {
    now(TurnOnUseCase::new(mocks.ports(), NEW.to_owned()).execute(port))
}

/// A Mac whose port is used so, and where the new program starts well.
fn ready(on: bool, used: PortUseEnum) -> PortMocks {
    let mut mocks = PortMocks::mac(on)
        .port_is(used)
        .takes_a_program()
        .answers(NEW);
    mocks.failed_updates.expect_delete().returning(|| Ok(()));
    mocks
}

#[test]
fn starts_the_program_at_a_free_port() {
    assert_eq!(turned_on(ready(false, PortUseEnum::Free), PORT), Ok(()));
}

#[test]
fn starts_anew_at_its_own_port_and_at_a_changed_one() {
    assert_eq!(turned_on(ready(true, PortUseEnum::Trainer), PORT), Ok(()));
    assert_eq!(turned_on(ready(true, PortUseEnum::Free), PORT + 1), Ok(()));
}

#[test]
fn needs_macos_before_anything_else() {
    let mut mocks = PortMocks::default();
    mocks.job.expect_is_supported().return_const(false);

    assert_eq!(turned_on(mocks, PORT), Err(PermanentRunError::NeedsMacos));
}

#[test]
fn never_touches_a_trainer_started_by_hand() {
    for (on, port) in [(false, PORT), (true, PORT + 1)] {
        let mocks = PortMocks::mac(on).port_is(PortUseEnum::Trainer);

        assert_eq!(
            turned_on(mocks, port),
            Err(PermanentRunError::TrainerRuns { port })
        );
    }
}

#[test]
fn never_touches_the_port_of_another_program() {
    for on in [false, true] {
        let mocks = PortMocks::mac(on).port_is(PortUseEnum::OtherProgram);

        assert_eq!(
            turned_on(mocks, PORT),
            Err(PermanentRunError::PortTaken { port: PORT })
        );
    }
}
