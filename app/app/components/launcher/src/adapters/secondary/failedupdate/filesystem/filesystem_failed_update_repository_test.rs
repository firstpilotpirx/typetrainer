use std::io::{Error, ErrorKind};

use super::FilesystemFailedUpdateRepository;

#[test]
fn a_refusal_names_the_file() {
    let updates = FilesystemFailedUpdateRepository::new("/h/failed.json".into());

    let refused = updates.refused(&Error::from(ErrorKind::PermissionDenied));

    assert!(
        refused
            .to_string()
            .starts_with("/h/failed.json cannot be used: ")
    );
}
