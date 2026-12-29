use super::DeviceAccessEnum;
use crate::core::domain::page_link_value_object::PageLinkValueObject;

#[test]
fn an_open_page_has_its_link() {
    let open = |port| DeviceAccessEnum::Open(PageLinkValueObject::of("device", port));

    assert_eq!(open(4747), open(4747));
    assert_ne!(open(4747), open(4748));
}
