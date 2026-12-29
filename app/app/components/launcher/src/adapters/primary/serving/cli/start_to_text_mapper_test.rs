use std::path::{Path, PathBuf};

use super::StartToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::core::domain::device_access_enum::DeviceAccessEnum;
use crate::core::domain::page_link_value_object::PageLinkValueObject;

const PORT: u16 = 4747;

fn mapper() -> StartToTextMapper {
    StartToTextMapper::new(PathBuf::from("/h"), TerminalStyleConfig::new(false))
}

fn link(address: &str) -> PageLinkValueObject {
    PageLinkValueObject::of(address, PORT)
}

#[test]
fn a_start_prints_the_link_and_how_to_stop() {
    let own = link("own");

    assert_eq!(
        mapper().running("1.2.3", &own, &DeviceAccessEnum::Closed),
        format!("✓ typetrainer 1.2.3 is running: {own}\nPress Ctrl+C to stop\n")
    );
}

#[test]
fn a_start_for_the_network_tells_about_other_devices() {
    let device = link("device");
    let open = DeviceAccessEnum::Open(device.clone());

    let printed = mapper().running("1.2.3", &link("own"), &open);
    assert!(printed.contains(&format!("\nOn other devices: {device}\n")));

    let printed = mapper().running("1.2.3", &link("own"), &DeviceAccessEnum::NoNetwork);
    assert!(printed.contains("in no network\n"), "{printed}");
}

#[test]
fn a_second_start_prints_the_link_of_the_first() {
    let own = link("own");

    assert_eq!(mapper().reused(&own), format!("● already running: {own}\n"));
}

#[test]
fn a_busy_port_is_named_with_the_way_to_another_one() {
    let taken = |port| mapper().port_taken(port, Path::new("/h/s.yaml"));

    assert_eq!(
        taken(4747),
        concat!(
            "✗ port 4747 is used by another program\n",
            "Set another one, such as port: 4748, in ~/s.yaml\n",
        )
    );
    assert!(taken(65535).contains("such as port: 65534"));
}

#[test]
fn any_other_failure_is_marked() {
    assert_eq!(mapper().failed("no words"), "✗ no words\n");
}
