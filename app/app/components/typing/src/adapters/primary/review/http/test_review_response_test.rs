use serde_json::{Value, json};

use super::{MarkedRunValueObject, PlaceMarkEnum, ReviewedTestValueObject, TestReviewResponse};
use crate::core::domain::review::test_review_value_object::TestReviewValueObject;
use crate::lib_test::start;

#[test]
fn every_mark_has_its_name() {
    let marks = [
        PlaceMarkEnum::Right,
        PlaceMarkEnum::Corrected,
        PlaceMarkEnum::Wrong,
    ];
    let text = marks.map(|mark| MarkedRunValueObject {
        letters: "a".to_owned(),
        mark,
    });
    let reviewed = ReviewedTestValueObject {
        started_at: start("their").started_at,
        seconds: 60,
        speed: 49_500,
        accuracy: 95_000,
        review: TestReviewValueObject {
            text: text.to_vec(),
            ..<_>::default()
        },
    };

    let told = serde_json::to_value(TestReviewResponse::from(reviewed)).unwrap();

    let runs = told["text"].as_array().unwrap().iter();
    let names: Vec<&Value> = runs.map(|run| &run["mark"]).collect();
    assert_eq!(names, ["right", "corrected", "wrong"]);
    assert_eq!(
        (&told["speed"], &told["seconds"]),
        (&json!(49.5), &json!(60))
    );
}
