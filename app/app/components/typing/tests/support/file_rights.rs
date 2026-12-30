//! Who may read and write a file.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

pub(crate) fn rights(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

pub(crate) fn set_rights(path: &Path, rights: u32) {
    std::fs::set_permissions(path, Permissions::from_mode(rights)).unwrap();
}
