use super::{ReviewedTestValueObject, TestIdValueObject, TestRowValueObject};
use crate::core::domain::review::corrections_value_object::CorrectionsValueObject;
use crate::core::domain::review::test_review_value_object::TestReviewValueObject;
use crate::lib_test::start;

#[test]
fn a_row_tells_how_many_mistakes_stayed() {
    let corrections = CorrectionsValueObject {
        mistakes: 5,
        corrected: 4,
        ..<_>::default()
    };
    let reviewed = ReviewedTestValueObject {
        started_at: start("their").started_at,
        seconds: 60,
        speed: 40_000,
        accuracy: 95_000,
        review: TestReviewValueObject {
            corrections,
            ..<_>::default()
        },
    };

    let row = TestRowValueObject::new(TestIdValueObject::from_numbers(0, 1), reviewed);

    assert_eq!((row.mistakes, row.left), (5, 1));
    assert_eq!((row.seconds, row.speed, row.accuracy), (60, 40_000, 95_000));
}
