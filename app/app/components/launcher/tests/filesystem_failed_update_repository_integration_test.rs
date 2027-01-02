//! The last failed update on a real disk.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/service_home.rs"]
mod service_home;

use launcher::FailedUpdateValueObject;
use service_home::ServiceHome;

#[test]
fn keeps_a_failed_update_until_it_is_deleted() {
    let home = ServiceHome::new();
    let failed = FailedUpdateValueObject {
        version: "1.2.3".to_owned(),
        time: "2027-01-05T18:20:00Z".parse().unwrap(),
        reason: vec!["no words".to_owned(), "no port".to_owned()],
    };
    let updates = home.ports().failed_updates;
    assert_eq!(updates.find(), Ok(None));

    updates.save(&failed).unwrap();
    assert_eq!(home.ports().failed_updates.find(), Ok(Some(failed)));

    updates.delete().unwrap();
    updates.delete().unwrap();
    assert_eq!(updates.find(), Ok(None));
}

#[test]
fn names_a_file_it_cannot_read() {
    let home = ServiceHome::new();
    std::fs::create_dir_all(home.file("")).unwrap();
    std::fs::write(home.file("failed-update.json"), "{}").unwrap();

    let error = home.ports().failed_updates.find().unwrap_err().to_string();

    assert!(error.contains("failed-update.json"), "{error}");
}
