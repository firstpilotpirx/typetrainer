//! The lines of the trainer on a real disk.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/service_home.rs"]
mod service_home;

use service_home::ServiceHome;

#[test]
fn reads_the_last_lines_and_the_port_until_it_is_emptied() {
    let home = ServiceHome::new();
    let log = home.ports().log;
    assert_eq!((log.last_lines(), log.port()), (Vec::new(), None));
    log.empty().unwrap();
    let printed = "✓ typetrainer 1.2.3 is running: http://127.0.0.1:5000\n✗ no words\n";
    std::fs::write(home.file("log.txt"), printed).unwrap();

    assert_eq!(log.port(), Some(5000));
    assert_eq!(log.last_lines(), printed.lines().collect::<Vec<_>>());

    log.empty().unwrap();
    assert_eq!((log.last_lines(), log.port()), (Vec::new(), None));
}
