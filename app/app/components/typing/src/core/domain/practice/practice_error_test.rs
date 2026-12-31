use super::PracticeError;

#[test]
fn the_error_names_what_is_wrong() {
    let unknown = PracticeError::UnknownGroup {
        group: "feet".to_owned(),
    };
    let outside = PracticeError::OutsideGroup {
        item: "q".to_owned(),
        group: "home-row".to_owned(),
    };

    assert_eq!(
        unknown.to_string(),
        "there is no group \"feet\" in this practice"
    );
    assert_eq!(
        outside.to_string(),
        "\"q\" is not in the group \"home-row\""
    );
    let twice = PracticeError::SpotTwice {
        item: "b".to_owned(),
    };
    assert_eq!(twice.to_string(), "spots names \"b\" twice");
}
