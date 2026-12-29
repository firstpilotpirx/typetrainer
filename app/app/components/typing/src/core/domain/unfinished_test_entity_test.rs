use super::UnfinishedTestEntity;
use crate::lib_test::{WHOLE, press, start};

#[test]
fn a_key_is_added_once() {
    let mut test = UnfinishedTestEntity::new(start("their"));
    assert_eq!(test.last_seq(), None);

    for seq in [0, 1, 1, 0] {
        test.add(press(seq));
    }

    assert_eq!(test.last_seq(), Some(1));
    assert_eq!(test.keys(), [press(0), press(1)]);
    assert_eq!(test.start(), &start("their"));
    assert_eq!(test.result(WHOLE).speed, 400);
}
