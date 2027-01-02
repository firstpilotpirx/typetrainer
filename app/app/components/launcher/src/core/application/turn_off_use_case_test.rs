use super::TurnOffUseCase;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::lib_test::{PortMocks, now};

fn turned_off(mocks: PortMocks) -> Result<(), PermanentRunError> {
    now(TurnOffUseCase::new(mocks.ports()).execute())
}

#[test]
fn ends_the_job_and_deletes_its_files() {
    let mut mocks = PortMocks::mac(true);
    mocks.job.expect_stop().times(1).returning(|| Ok(()));
    mocks.programs.expect_delete().times(1).returning(|| Ok(()));

    assert_eq!(turned_off(mocks), Ok(()));
}

#[test]
fn keeps_the_files_of_a_program_that_does_not_end() {
    let mut mocks = PortMocks::mac(true);
    let refused = PermanentRunError::Refused("it does not end".to_owned());
    let answer = refused.clone();
    mocks.job.expect_stop().return_once(move || Err(answer));

    assert_eq!(turned_off(mocks), Err(refused));
}

#[test]
fn needs_macos() {
    let mut mocks = PortMocks::default();
    mocks.job.expect_is_supported().return_const(false);

    assert_eq!(turned_off(mocks), Err(PermanentRunError::NeedsMacos));
}
