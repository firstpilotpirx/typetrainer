//! The program of the permanent run on a real disk.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/service_home.rs"]
mod service_home;

use service_home::ServiceHome;

#[test]
fn the_installed_program_is_a_copy_that_later_builds_do_not_reach() {
    let home = ServiceHome::new();

    home.ports().programs.install().unwrap();
    std::fs::write(home.folder.path().join("program"), "a later build").unwrap();

    let installed = std::fs::read_to_string(home.file("typetrainer")).unwrap();
    assert_eq!(installed, "first");
}

#[test]
fn the_previous_program_is_kept_and_comes_back_once() {
    let home = ServiceHome::new();
    let programs = home.ports().programs;
    programs.install().unwrap();
    std::fs::write(home.folder.path().join("program"), "second").unwrap();
    programs.install().unwrap();

    programs.take_back().unwrap();

    let installed = std::fs::read_to_string(home.file("typetrainer")).unwrap();
    assert_eq!(installed, "first");
    assert!(programs.take_back().is_err());
}

#[test]
fn a_program_that_is_gone_leaves_the_installed_one() {
    let home = ServiceHome::new();
    let programs = home.ports().programs;
    programs.install().unwrap();
    std::fs::remove_file(home.folder.path().join("program")).unwrap();

    assert!(programs.install().is_err());

    let installed = std::fs::read_to_string(home.file("typetrainer")).unwrap();
    assert_eq!(installed, "first");
}

#[test]
fn deletes_its_own_folder_only_and_may_be_asked_twice() {
    let home = ServiceHome::new();
    let programs = home.ports().programs;
    programs.install().unwrap();
    let journal = home
        .folder
        .path()
        .join(".local/share/typetrainer/journal.jsonl");
    std::fs::write(&journal, "typed").unwrap();

    programs.delete().unwrap();
    programs.delete().unwrap();

    assert!(!home.file("").exists());
    assert_eq!(std::fs::read_to_string(journal).unwrap(), "typed");
}
