use super::StartTimedTestRequest;

#[test]
fn the_length_is_read() {
    let request: StartTimedTestRequest = serde_json::from_str(r#"{"seconds":120}"#).unwrap();

    assert_eq!(request.seconds, 120);
    assert!(request.practice.is_none());
}

#[test]
fn an_unknown_field_is_refused() {
    assert!(serde_json::from_str::<StartTimedTestRequest>(r#"{"seconds":60,"mode":"x"}"#).is_err());
}

#[test]
fn a_wrong_length_or_practice_is_refused_with_its_reason() {
    let wish = |seconds: u16, capitals: bool| {
        let body = format!(
            r#"{{"seconds":{seconds},"practice":{{"what":"symbols","group":"all","chosen":[],"capitals":{capitals}}}}}"#
        );
        serde_json::from_str::<StartTimedTestRequest>(&body)
            .unwrap()
            .wish()
    };

    let (length, practice) = wish(60, false).unwrap();
    assert_eq!(length.seconds(), 60);
    assert_eq!(practice.unwrap().group(), "all");
    assert!(wish(301, false).unwrap_err().contains("from 10 to 300"));
    assert!(wish(60, true).unwrap_err().contains("capital"));
}
