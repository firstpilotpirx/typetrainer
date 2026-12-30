use std::io;

use super::{JournalError, StatsError};

#[test]
fn tells_the_reason() {
    let journal = JournalError {
        folder: "journal".to_owned(),
        reason: "denied".to_owned(),
    };

    assert_eq!(
        StatsError::from(journal.clone()).to_string(),
        journal.to_string()
    );
    assert_eq!(
        StatsError::from(io::Error::other("full")).to_string(),
        "the statistics cannot be printed: full"
    );
}
