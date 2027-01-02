use crate::core::application::permanent_run_error::PermanentRunError;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;
use crate::core::domain::page_link_value_object::PageLinkValueObject;
use crate::lib_test::{PORT, texts};

fn link() -> PageLinkValueObject {
    PageLinkValueObject::of("own", PORT)
}

fn lines() -> Vec<String> {
    vec!["✗ the word list cannot be read".to_owned()]
}

#[test]
fn prints_a_trainer_that_always_runs() {
    let first = format!("✓ typetrainer 0.10.0 always runs: {}\n", link());

    assert_eq!(texts().running("0.10.0", PORT), first);
    assert_eq!(
        texts().turned_on("0.10.0", PORT),
        format!("{first}It starts by itself after a login. Turn it off: typetrainer service off\n")
    );
}

#[test]
fn prints_a_permanent_run_that_is_off() {
    assert_eq!(
        texts().turned_off(),
        "✓ the trainer no longer runs by itself\n"
    );
    assert_eq!(
        texts().off(),
        "● the trainer does not run by itself\nTurn it on: typetrainer service on\n"
    );
}

#[test]
fn prints_why_the_update_waits() {
    assert_eq!(
        texts().waiting(),
        "● a test is under way: the update waits for its end\n"
    );
}

#[test]
fn prints_the_last_lines_of_a_silent_trainer() {
    assert_eq!(
        texts().silent(PORT, &lines()),
        format!(
            "✗ typetrainer always runs, but does not answer: {}\n  the word list cannot be read\n",
            link()
        )
    );
}

#[test]
fn prints_when_and_why_an_update_failed() {
    let failed = FailedUpdateValueObject {
        version: "0.12.0".to_owned(),
        time: "2027-01-05T18:20:59Z".parse().unwrap(),
        reason: lines(),
    };

    assert_eq!(
        texts().failed_update(&failed),
        concat!(
            "⚠ the update to 0.12.0 failed on 2027-01-05 18:20\n",
            "  the word list cannot be read\n",
        )
    );
}

#[test]
fn prints_what_runs_after_a_failed_start() {
    let text = |error| texts().error("0.12.0", &error);
    let taken_back = |previous: Option<&str>| PermanentRunError::TakenBack {
        previous: previous.map(str::to_owned),
        last_lines: lines(),
    };
    let reason = "  the word list cannot be read\n";

    assert_eq!(
        text(taken_back(Some("0.11.0"))),
        format!("✗ typetrainer 0.12.0 did not start; 0.11.0 runs again\n{reason}")
    );
    assert_eq!(
        text(taken_back(None)),
        format!(
            "✗ typetrainer 0.12.0 did not start; the previous version does not answer either\n{reason}"
        )
    );
    assert_eq!(
        text(PermanentRunError::NotStarted {
            last_lines: lines()
        }),
        format!("✗ typetrainer 0.12.0 did not start\n{reason}")
    );
}

#[test]
fn prints_what_to_do_about_a_busy_port() {
    let text = |error| texts().error("0.12.0", &error);

    assert_eq!(
        text(PermanentRunError::TrainerRuns { port: PORT }),
        format!(
            "✗ a trainer started by hand runs: {}\nStop it first, then run typetrainer service on again\n",
            link()
        )
    );
    assert_eq!(
        text(PermanentRunError::PortTaken { port: PORT }),
        concat!(
            "✗ port 4747 is used by another program\n",
            "Set another one, such as port: 4748, in ~/s.yaml\n",
        )
    );
}

#[test]
fn prints_any_other_reason_as_it_is() {
    assert_eq!(
        texts().error("0.12.0", &PermanentRunError::NeedsMacos),
        "✗ the permanent run needs macOS\n"
    );
}
