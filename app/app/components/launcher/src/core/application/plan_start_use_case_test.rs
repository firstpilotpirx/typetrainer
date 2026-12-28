use std::future::Future;
use std::path::Path;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

use super::PlanStartUseCase;
use crate::core::application::computer_address_service::MockComputerAddressService;
use crate::core::application::port_probe_service::MockPortProbeService;
use crate::core::domain::device_access_enum::DeviceAccessEnum;
use crate::core::domain::page_link_value_object::PageLinkValueObject;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::core::domain::start_plan_enum::StartPlanEnum;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

/// The answer of a future whose ports answer at once.
fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("the ports answer at once"),
    }
}

fn plan(used: PortUseEnum, network: bool, device: Option<&'static str>) -> StartPlanEnum {
    let mut ports = MockPortProbeService::new();
    ports
        .expect_probe()
        .withf(|port| *port == 4747)
        .return_const(used);
    let mut addresses = MockComputerAddressService::new();
    addresses.expect_own().returning(|| "own".to_owned());
    addresses
        .expect_on_network()
        .returning(move || device.map(str::to_owned));
    let settings = TrainerSettingsValueObject {
        network,
        ..TrainerSettingsValueObject::defaults(Path::new("/h"))
    };
    now(PlanStartUseCase::new(Arc::new(ports), Arc::new(addresses)).execute(&settings))
}

fn serve(devices: DeviceAccessEnum) -> StartPlanEnum {
    StartPlanEnum::Serve {
        link: PageLinkValueObject::of("own", 4747),
        devices,
    }
}

#[test]
fn a_running_trainer_is_reused() {
    let link = PageLinkValueObject::of("own", 4747);

    assert_eq!(
        plan(PortUseEnum::Trainer, false, None),
        StartPlanEnum::Reuse(link)
    );
}

#[test]
fn another_program_keeps_its_port() {
    assert_eq!(
        plan(PortUseEnum::OtherProgram, true, Some("device")),
        StartPlanEnum::PortTaken
    );
}

#[test]
fn other_devices_are_told_only_about_an_open_page() {
    let open = DeviceAccessEnum::Open(PageLinkValueObject::of("device", 4747));

    assert_eq!(
        plan(PortUseEnum::Free, false, Some("device")),
        serve(DeviceAccessEnum::Closed)
    );
    assert_eq!(plan(PortUseEnum::Free, true, Some("device")), serve(open));
    assert_eq!(
        plan(PortUseEnum::Free, true, None),
        serve(DeviceAccessEnum::NoNetwork)
    );
}
