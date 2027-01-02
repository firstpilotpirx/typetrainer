use crate::TestIdValueObject;
use crate::lib_test::use_cases;

#[test]
fn an_unknown_test_has_no_report() {
    let reports = &use_cases().test_reports;
    let test = TestIdValueObject::from_numbers(0, 1);

    assert_eq!(reports.weak_spots.execute(&test).unwrap(), None);
    assert_eq!(reports.review.execute(&test).unwrap(), None);
}
