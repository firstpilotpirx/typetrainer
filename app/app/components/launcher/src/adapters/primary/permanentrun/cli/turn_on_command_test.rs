use super::TurnOnCommand;
use crate::core::application::turn_on_use_case::TurnOnUseCase;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::lib_test::{Ended, NEW, PORT, PortMocks, ended, terminal, texts};

/// Turns on at the port of the settings; without one they are broken.
async fn turned_on(mocks: PortMocks, port: Option<u16>) -> Ended {
    let command = TurnOnCommand {
        terminal: terminal(port),
        use_case: TurnOnUseCase::new(mocks.ports(), NEW.to_owned()),
    };
    ended(async |out, err| command.run(out, err).await).await
}

#[tokio::test]
async fn prints_the_link_of_the_settings() {
    let mut mocks = PortMocks::mac(false)
        .port_is(PortUseEnum::Free)
        .takes_a_program()
        .answers(NEW);
    mocks.failed_updates.expect_delete().returning(|| Ok(()));

    let ended = turned_on(mocks, Some(PORT + 1)).await;

    assert_eq!((ended.code, ended.err.as_str()), (0, ""));
    assert_eq!(ended.out, texts().turned_on(NEW, PORT + 1));
}

#[tokio::test]
async fn prints_a_failure_apart() {
    let mocks = PortMocks::mac(false).port_is(PortUseEnum::OtherProgram);

    let ended = turned_on(mocks, Some(PORT)).await;

    assert_eq!((ended.code, ended.out.as_str()), (1, ""));
    assert!(ended.err.contains("port 4747 is used"));
}

#[tokio::test]
async fn asks_nothing_more_with_broken_settings() {
    let ended = turned_on(PortMocks::default(), None).await;

    assert_eq!((ended.code, ended.out.as_str()), (1, ""));
    assert!(ended.err.contains("~/s.yaml"));
}
