use jiff::Timestamp;

use super::ShowPermanentRunUseCase;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;
use crate::core::domain::permanent_run_state_enum::PermanentRunStateEnum;
use crate::lib_test::{PORT, PortMocks, now};

/// The state, asked while the settings already name another port.
fn state(mocks: PortMocks) -> PermanentRunStateEnum {
    now(ShowPermanentRunUseCase::new(mocks.ports()).execute(PORT + 1)).unwrap()
}

#[test]
fn tells_the_version_the_port_it_runs_at_and_the_failed_update() {
    let failed = FailedUpdateValueObject {
        version: "2.0.0".to_owned(),
        time: Timestamp::UNIX_EPOCH,
        reason: vec!["no words".to_owned()],
    };
    let mut mocks = PortMocks::mac(true).answers("1.0.0");
    let kept = failed.clone();
    mocks
        .failed_updates
        .expect_find()
        .return_once(move || Ok(Some(kept)));

    assert_eq!(
        state(mocks),
        PermanentRunStateEnum::On {
            version: "1.0.0".to_owned(),
            port: PORT,
            failed_update: Some(failed),
        }
    );
}

#[test]
fn a_trainer_that_does_not_answer_is_silent() {
    let mut mocks = PortMocks::mac(true);
    mocks.failed_updates.expect_find().returning(|| Ok(None));
    mocks.trainers.expect_find().return_const(None);
    mocks
        .log
        .expect_last_lines()
        .returning(|| vec!["no words".to_owned()]);

    assert_eq!(
        state(mocks),
        PermanentRunStateEnum::Silent {
            port: PORT,
            last_lines: vec!["no words".to_owned()],
            failed_update: None,
        }
    );
}

#[test]
fn is_off_without_a_job_and_on_another_system() {
    let mut other = PortMocks::default();
    other.job.expect_is_supported().return_const(false);

    for mocks in [PortMocks::mac(false), other] {
        assert_eq!(state(mocks), PermanentRunStateEnum::Off);
    }
}
