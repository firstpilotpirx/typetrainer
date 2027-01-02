use std::io::{Error, ErrorKind};
use std::path::Path;

use super::{FilesystemServiceProgramRepository, ignore_missing, refused};

#[test]
fn the_installed_program_is_in_its_own_folder() {
    let programs = FilesystemServiceProgramRepository::new("/build/t".into(), "/h/s".into());

    assert_eq!(programs.program(), Path::new("/h/s/typetrainer"));
}

#[test]
fn only_a_missing_file_is_no_failure() {
    assert!(ignore_missing(Err(ErrorKind::NotFound.into())).is_ok());
    assert!(ignore_missing(Err(ErrorKind::PermissionDenied.into())).is_err());
}

#[test]
fn a_refusal_names_the_folder() {
    let error = refused("cannot delete", Path::new("/h/s"), &Error::other("busy"));

    assert_eq!(error.to_string(), "cannot delete /h/s: busy");
}
