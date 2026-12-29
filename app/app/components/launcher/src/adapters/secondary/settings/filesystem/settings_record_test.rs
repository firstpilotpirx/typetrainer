use super::SettingsRecord;
use crate::core::domain::setting_name_enum::SettingNameEnum;

#[test]
fn takes_every_setting_the_trainer_knows() {
    for setting in SettingNameEnum::ALL {
        let text = format!("{}: x", setting.name());
        let record: SettingsRecord = serde_norway::from_str(&text).unwrap();
        assert_ne!(record, SettingsRecord::default(), "{text}");
    }
}

#[test]
fn refuses_an_unknown_setting() {
    assert!(serde_norway::from_str::<SettingsRecord>("colour: red").is_err());
}

#[test]
fn reads_an_empty_setting_as_left_out() {
    let record: SettingsRecord = serde_norway::from_str("port:").unwrap();
    assert_eq!(record, SettingsRecord::default());
}
