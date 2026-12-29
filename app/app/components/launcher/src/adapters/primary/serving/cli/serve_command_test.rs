use std::io::{Error, ErrorKind};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;

use super::{ServeCommand, reach};
use crate::adapters::primary::serving::cli::load_settings_command::LoadSettingsCommand;
use crate::adapters::primary::serving::cli::settings_error_to_text_mapper::SettingsErrorToTextMapper;
use crate::adapters::primary::serving::cli::start_to_text_mapper::StartToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::core::application::computer_address_service::MockComputerAddressService;
use crate::core::application::load_settings_use_case::LoadSettingsUseCase;
use crate::core::application::plan_start_use_case::PlanStartUseCase;
use crate::core::application::port_probe_service::MockPortProbeService;
use crate::core::application::settings_repository::MockSettingsRepository;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

fn command(used: PortUseEnum) -> ServeCommand {
    let home = PathBuf::from("/h");
    let style = TerminalStyleConfig::new(false);
    let mut settings = MockSettingsRepository::new();
    settings.expect_find().returning(|_| Ok(None));
    let mut ports = MockPortProbeService::new();
    ports.expect_probe().return_const(used);
    let mut addresses = MockComputerAddressService::new();
    addresses.expect_own().returning(|| "own".to_owned());
    ServeCommand {
        config_file: None,
        version: "1.2.3".to_owned(),
        settings: LoadSettingsCommand::new(
            LoadSettingsUseCase::new(
                Arc::new(settings),
                home.join("s.yaml"),
                TrainerSettingsValueObject::defaults(&home),
            ),
            SettingsErrorToTextMapper::new(home.clone(), style),
        ),
        plan: PlanStartUseCase::new(Arc::new(ports), Arc::new(addresses)),
        texts: StartToTextMapper::new(home, style),
    }
}

/// The exit code and both streams of a start that never gets to serving.
async fn ended(used: PortUseEnum) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let build = async |_: &TrainerSettingsValueObject| -> Result<Router, String> {
        panic!("nothing is built")
    };
    let code = command(used)
        .run(build, std::future::pending(), &mut out, &mut err)
        .await;
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (code, text(out), text(err))
}

#[tokio::test]
async fn a_second_start_ends_with_success() {
    let (code, out, err) = ended(PortUseEnum::Trainer).await;

    assert_eq!((code, err.as_str()), (0, ""));
    assert!(out.starts_with("● already running: "), "{out}");
}

#[tokio::test]
async fn a_busy_port_fails_the_start() {
    let (code, out, err) = ended(PortUseEnum::OtherProgram).await;

    assert_eq!((code, out.as_str()), (1, ""));
    assert!(
        err.contains("port 4747") && err.contains("~/s.yaml"),
        "{err}"
    );
}

#[test]
fn a_port_taken_in_between_is_a_busy_port_too() {
    let settings = TrainerSettingsValueObject::defaults(Path::new("/h"));
    let text = |kind| command(PortUseEnum::Free).not_bound(&settings, &Error::from(kind));

    assert!(text(ErrorKind::AddrInUse).contains("is used by another program"));
    assert!(text(ErrorKind::PermissionDenied).contains("port 4747 cannot be opened"));
}

#[test]
fn only_the_settings_open_the_page_to_the_network() {
    let closed = TrainerSettingsValueObject::defaults(Path::new("/h"));
    let open = TrainerSettingsValueObject {
        network: true,
        ..closed.clone()
    };

    assert_eq!(reach(&closed), Ipv4Addr::LOCALHOST);
    assert_eq!(reach(&open), Ipv4Addr::UNSPECIFIED);
}
