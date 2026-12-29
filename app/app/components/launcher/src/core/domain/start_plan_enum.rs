//! What a start of the trainer leads to.

use super::device_access_enum::DeviceAccessEnum;
use super::page_link_value_object::PageLinkValueObject;

/// The way one start goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StartPlanEnum {
    /// The page is served from now on.
    Serve {
        link: PageLinkValueObject,
        devices: DeviceAccessEnum,
    },
    /// A trainer runs already; its page is at this link.
    Reuse(PageLinkValueObject),
    /// Another program holds the port.
    PortTaken,
}

#[cfg(test)]
#[path = "start_plan_enum_test.rs"]
mod start_plan_enum_test;
