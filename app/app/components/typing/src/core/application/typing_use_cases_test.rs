use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::lib_test::{WHOLE, length, press, start, use_cases};

#[test]
fn a_test_goes_through_all_use_cases() {
    let cases = use_cases();
    let test = cases.start.execute(length(60), None).unwrap();
    let start = TestStartValueObject {
        words: test.words().clone(),
        ..start("other")
    };
    let keys = KeyBatchValueObject::from_keys(vec![press(0)]).unwrap();

    cases.record.execute(test.id(), Some(start), keys).unwrap();
    let result = cases.finish.execute(test.id(), WHOLE).unwrap();

    assert_eq!(result.speed, 200);
    assert_eq!(cases.show.execute(test.id()), Some(result));
}
