use jiff::Timestamp;

use super::ShowPermanentRunCommand;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::application::show_permanent_run_use_case::ShowPermanentRunUseCase;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;
use crate::lib_test::{NEW, PORT, PortMocks, ended, terminal, texts};

/// The state, asked with broken settings.
async fn shown(mocks: PortMocks) -> (u8, String, String) {
    let command = ShowPermanentRunCommand {
        terminal: terminal(None),
        use_case: ShowPermanentRunUseCase::new(mocks.ports()),
    };
    let ended = ended(async |out, err| command.run(out, err).await).await;
    (ended.code, ended.out, ended.err)
}

fn failed() -> FailedUpdateValueObject {
    FailedUpdateValueObject {
        version: NEW.to_owned(),
        time: Timestamp::UNIX_EPOCH,
        reason: vec!["no words".to_owned()],
    }
}

#[tokio::test]
async fn prints_the_running_version_and_the_failed_update() {
    let mut mocks = PortMocks::mac(true).answers("1.0.0");
    mocks
        .failed_updates
        .expect_find()
        .returning(|| Ok(Some(failed())));

    assert_eq!(
        shown(mocks).await,
        (
            0,
            texts().running("1.0.0", PORT) + &texts().failed_update(&failed()),
            String::new()
        )
    );
}

#[tokio::test]
async fn a_silent_trainer_is_an_error() {
    let mut mocks = PortMocks::mac(true);
    mocks.failed_updates.expect_find().returning(|| Ok(None));
    mocks.trainers.expect_find().return_const(None);
    mocks.log.expect_last_lines().returning(Vec::new);

    assert_eq!(
        shown(mocks).await,
        (1, String::new(), texts().silent(PORT, &[]))
    );
}

#[tokio::test]
async fn off_is_no_error() {
    assert_eq!(
        shown(PortMocks::mac(false)).await,
        (0, texts().off(), String::new())
    );
}

#[tokio::test]
async fn a_system_that_does_not_tell_is_an_error() {
    let mut mocks = PortMocks::default();
    mocks.job.expect_is_supported().return_const(true);
    mocks
        .job
        .expect_is_on()
        .returning(|| Err(PermanentRunError::Refused("no answer".to_owned())));

    assert_eq!(
        shown(mocks).await,
        (1, String::new(), "✗ no answer\n".to_owned())
    );
}
