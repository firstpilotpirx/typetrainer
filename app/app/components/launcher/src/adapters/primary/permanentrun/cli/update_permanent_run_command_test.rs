use super::UpdatePermanentRunCommand;
use crate::core::application::update_permanent_run_use_case::UpdatePermanentRunUseCase;
use crate::lib_test::{Ended, NEW, PORT, PortMocks, ended, terminal, texts, trainer};

async fn updated(mocks: PortMocks) -> Ended {
    let use_case = UpdatePermanentRunUseCase::new(mocks.ports(), NEW.to_owned());
    let terminal = terminal(Some(PORT));
    let command = UpdatePermanentRunCommand { terminal, use_case };
    ended(async |out, err| command.run(out, err).await).await
}

#[tokio::test]
async fn prints_that_it_waits_before_the_new_version() {
    let mut mocks = PortMocks::mac(true).takes_a_program();
    mocks
        .trainers
        .expect_find()
        .times(1)
        .return_const(Some(trainer("1.0.0", true)));
    mocks.failed_updates.expect_delete().returning(|| Ok(()));

    let ended = updated(mocks.answers(NEW)).await;

    assert_eq!(
        (ended.code, ended.out),
        (0, texts().waiting() + &texts().running(NEW, PORT))
    );
}

#[tokio::test]
async fn succeeds_while_the_permanent_run_is_off() {
    let ended = updated(PortMocks::mac(false)).await;

    assert_eq!((ended.code, ended.out), (0, texts().off()));
}

#[tokio::test]
async fn fails_when_the_new_version_does_not_start() {
    let mut mocks = PortMocks::mac(true).takes_a_program().answers("1.0.0");
    mocks.programs.expect_take_back().returning(|| Ok(()));
    mocks.failed_updates.expect_save().returning(|_| Ok(()));

    let ended = updated(mocks).await;

    assert_eq!((ended.code, ended.out.as_str()), (1, ""));
    assert!(
        ended
            .err
            .starts_with("✗ typetrainer 2.0.0 did not start; 1.0.0 runs again\n"),
        "{}",
        ended.err
    );
}
