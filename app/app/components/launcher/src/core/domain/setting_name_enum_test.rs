use super::SettingNameEnum;
use crate::core::domain::port_value_object::PortValueObject;

#[test]
fn names_every_setting_once() {
    let names = SettingNameEnum::ALL.map(SettingNameEnum::name);

    assert_eq!(names, ["port", "network", "journal_folder", "words_file"]);
}

#[test]
fn tells_the_ports_the_trainer_takes() {
    let allowed = SettingNameEnum::Port.allowed();

    assert!(allowed.contains(&PortValueObject::LOWEST.to_string()));
    assert!(allowed.contains(&u16::MAX.to_string()));
    assert_eq!(
        SettingNameEnum::Port.example(),
        PortValueObject::DEFAULT.number().to_string()
    );
}

#[test]
fn gives_an_example_for_every_setting() {
    for setting in SettingNameEnum::ALL {
        assert!(!setting.example().is_empty(), "{}", setting.name());
        assert!(setting.allowed().ends_with("needed") || setting.allowed().contains("~/"));
    }
}
