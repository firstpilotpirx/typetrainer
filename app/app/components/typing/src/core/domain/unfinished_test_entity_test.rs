use super::UnfinishedTestEntity;
use crate::lib_test::{WHOLE, length, press};

#[test]
fn a_key_is_added_once() {
    let mut test = UnfinishedTestEntity::new(length(60));
    assert_eq!(test.last_seq(), None);

    for seq in [0, 1, 1, 0] {
        test.add(press(seq));
    }

    assert_eq!(test.last_seq(), Some(1));
    assert_eq!(test.result(WHOLE).speed, 400);
}
