use serde_json::json;

use super::{LessonMarkResponse, LessonMarkValueObject};

#[test]
fn only_a_mix_names_its_group() {
    let told = |mix: Option<&str>| {
        let lesson = LessonMarkValueObject {
            capitals: true,
            mix: mix.map(str::to_owned),
        };
        serde_json::to_value(LessonMarkResponse::from(Some(&lesson))).unwrap()
    };

    assert_eq!(told(None), json!({ "capitals": true }));
    assert_eq!(told(Some("all")), json!({ "capitals": true, "mix": "all" }));
}
