use super::{PracticeError, RandomError, StartTestError};

#[test]
fn the_error_reads_as_its_cause() {
    let random = RandomError {
        reason: "none".to_owned(),
    };

    assert_eq!(
        StartTestError::from(random.clone()).to_string(),
        random.to_string()
    );
    assert_eq!(
        StartTestError::from(PracticeError::NoWord).to_string(),
        PracticeError::NoWord.to_string()
    );
}
