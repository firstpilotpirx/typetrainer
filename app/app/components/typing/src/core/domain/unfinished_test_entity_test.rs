use super::UnfinishedTestEntity;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;

fn press(seq: u32) -> KeyEventValueObject {
    KeyEventValueObject {
        seq,
        kind: KeyKindEnum::Press,
        at_ms: 0,
        expected: 't',
        typed: TypedKeyValueObject::from_text("t").unwrap(),
        place: KeyPlaceValueObject {
            word: 0,
            position: seq,
        },
        correction: false,
    }
}

#[test]
fn a_key_is_added_once() {
    let mut test = UnfinishedTestEntity::new(TestLengthEnum::Short);
    assert_eq!(test.last_seq(), None);

    for seq in [0, 1, 1, 0] {
        test.add(press(seq));
    }

    let ending = TestEndingValueObject {
        ended: TestEndEnum::Time,
        elapsed_ms: 60_000,
    };
    assert_eq!(test.last_seq(), Some(1));
    assert_eq!(test.result(ending).speed, 400);
}
