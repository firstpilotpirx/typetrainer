use super::{TestListValueObject, TestRowValueObject};
use crate::TestIdValueObject;
use crate::lib_test::start;

#[test]
fn a_shorter_list_still_tells_how_many_tests_there_are() {
    let row = |id| TestRowValueObject {
        test: TestIdValueObject::from_numbers(0, id),
        started_at: start("their").started_at,
        seconds: 60,
        speed: 0,
        accuracy: 0,
        mistakes: 0,
        left: 0,
    };
    let list = TestListValueObject {
        count: 3,
        rows: vec![row(1), row(2), row(3)],
        ..<_>::default()
    };

    let first = list.first(2);

    assert_eq!((first.count, first.rows), (3, vec![row(1), row(2)]));
}
