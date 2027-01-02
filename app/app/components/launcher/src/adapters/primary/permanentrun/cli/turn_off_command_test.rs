use super::TurnOffCommand;
use crate::core::application::turn_off_use_case::TurnOffUseCase;
use crate::lib_test::{Ended, PortMocks, ended, terminal, texts};

async fn turned_off(mocks: PortMocks) -> Ended {
    let command = TurnOffCommand {
        terminal: terminal(None),
        use_case: TurnOffUseCase::new(mocks.ports()),
    };
    ended(async |out, err| command.run(out, err).await).await
}

#[tokio::test]
async fn tells_that_nothing_runs_by_itself() {
    let mut mocks = PortMocks::mac(true);
    mocks.job.expect_stop().returning(|| Ok(()));
    mocks.programs.expect_delete().returning(|| Ok(()));

    let ended = turned_off(mocks).await;

    assert_eq!((ended.code, ended.out), (0, texts().turned_off()));
    assert_eq!(ended.err, "");
}

#[tokio::test]
async fn prints_a_failure_apart() {
    let mut mocks = PortMocks::default();
    mocks.job.expect_is_supported().return_const(false);

    let ended = turned_off(mocks).await;

    assert_eq!((ended.code, ended.out.as_str()), (1, ""));
    assert_eq!(
        ended.err,
        "✗ the permanent run needs macOS
"
    );
}
