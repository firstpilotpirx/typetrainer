//! The made-up row the unit tests of the lists share.

use crate::TestIdValueObject;
use crate::core::domain::review::test_row_value_object::TestRowValueObject;
use crate::lib_test::{MINUTE, start};

/// The row of a test of a minute with the id `a`; one of its mistakes stayed.
pub(crate) fn test_row() -> TestRowValueObject {
    const ID: u64 = 0xa;
    const SPEED: u32 = 49_500;
    const ACCURACY: u32 = 95_000;
    const MISTAKES: u32 = 6;
    TestRowValueObject {
        test: TestIdValueObject::from_numbers(0, ID),
        started_at: start("their").started_at,
        seconds: MINUTE.into(),
        speed: SPEED,
        accuracy: ACCURACY,
        mistakes: MISTAKES,
        left: 1,
    }
}
