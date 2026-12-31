use super::{LadderLineRequest, LadderLineValueObject};
use crate::lib_test::{ladder_line, spot};
use crate::{LadderStepEnum, PracticeKindEnum};

#[test]
fn every_field_reaches_the_line() {
    let body = r#"{"what":"words","name":"job","step":"words","words":["job","rob"]}"#;
    let request: LadderLineRequest = serde_json::from_str(body).unwrap();

    let job = spot(PracticeKindEnum::Words, "job");
    assert_eq!(
        LadderLineValueObject::from(request),
        ladder_line(&job, LadderStepEnum::Words, "job rob")
    );
}
