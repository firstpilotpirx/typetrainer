//! Decides what a start of the trainer leads to.

use std::sync::Arc;

use super::computer_address_service::ComputerAddressService;
use super::port_probe_service::PortProbeService;
use crate::core::domain::device_access_enum::DeviceAccessEnum;
use crate::core::domain::page_link_value_object::PageLinkValueObject;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::core::domain::start_plan_enum::StartPlanEnum;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

/// Reuses a running trainer, or plans where the page of a new one is.
pub(crate) struct PlanStartUseCase {
    ports: Arc<dyn PortProbeService>,
    addresses: Arc<dyn ComputerAddressService>,
}

impl PlanStartUseCase {
    pub(crate) fn new(
        ports: Arc<dyn PortProbeService>,
        addresses: Arc<dyn ComputerAddressService>,
    ) -> Self {
        Self { ports, addresses }
    }

    pub(crate) async fn execute(&self, settings: &TrainerSettingsValueObject) -> StartPlanEnum {
        let port = settings.port();
        let link = PageLinkValueObject::of(&self.addresses.own(), port);
        match self.ports.probe(port).await {
            PortUseEnum::Trainer => StartPlanEnum::Reuse(link),
            PortUseEnum::OtherProgram => StartPlanEnum::PortTaken,
            PortUseEnum::Free => StartPlanEnum::Serve {
                link,
                devices: self.devices(settings),
            },
        }
    }

    fn devices(&self, settings: &TrainerSettingsValueObject) -> DeviceAccessEnum {
        if !settings.network() {
            return DeviceAccessEnum::Closed;
        }
        self.addresses
            .on_network()
            .map_or(DeviceAccessEnum::NoNetwork, |address| {
                DeviceAccessEnum::Open(PageLinkValueObject::of(&address, settings.port()))
            })
    }
}

#[cfg(test)]
#[path = "plan_start_use_case_test.rs"]
mod plan_start_use_case_test;
