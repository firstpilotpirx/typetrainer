use std::path::Path;

use super::short_path;

#[test]
fn shortens_only_the_home_folder() {
    let shown = |file| short_path(Path::new("/h"), Path::new(file));

    assert_eq!(shown("/h/a/s.yaml"), "~/a/s.yaml");
    assert_eq!(shown("/other/s.yaml"), "/other/s.yaml");
}
