use super::StartPlanEnum;
use crate::core::domain::device_access_enum::DeviceAccessEnum;
use crate::core::domain::page_link_value_object::PageLinkValueObject;

#[test]
fn a_new_start_is_no_reuse() {
    let link = PageLinkValueObject::of("computer", 4747);
    let serve = StartPlanEnum::Serve {
        link: link.clone(),
        devices: DeviceAccessEnum::Closed,
    };

    assert_ne!(serve, StartPlanEnum::Reuse(link));
}
