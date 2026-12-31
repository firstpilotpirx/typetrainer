use super::{AddLineError, RandomError};

#[test]
fn the_error_reads_as_its_cause() {
    let random = RandomError {
        reason: "none".to_owned(),
    };

    let too_many = AddLineError::TooMany { lines: 3 };
    assert!(too_many.to_string().contains("the 3 lines"));
    assert_eq!(
        AddLineError::from(random.clone()).to_string(),
        random.to_string()
    );
}
