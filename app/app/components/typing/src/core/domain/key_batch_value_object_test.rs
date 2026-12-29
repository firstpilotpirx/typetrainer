use super::KeyBatchValueObject;
use crate::lib_test::press;

fn batch<const N: usize>(numbers: [u32; N]) -> Option<KeyBatchValueObject> {
    KeyBatchValueObject::from_keys(numbers.map(press).to_vec())
}

#[test]
fn the_numbers_of_a_batch_rise() {
    assert!(batch([1, 2, 5]).is_some());
    assert!(batch([1, 1]).is_none());
    assert!(batch([2, 1]).is_none());
}

#[test]
fn a_batch_gives_the_keys_after_a_number() {
    let numbers = |last| -> Vec<u32> {
        let keys = batch([1, 2, 3]).unwrap().after(last);
        keys.map(|key| key.seq).collect()
    };

    assert_eq!(numbers(None), [1, 2, 3]);
    assert_eq!(numbers(Some(2)), [3]);
    assert_eq!(numbers(Some(3)), [0; 0]);
}

#[test]
fn a_batch_can_be_empty() {
    assert!(batch([]).unwrap().is_empty());
    assert!(!batch([1]).unwrap().is_empty());
}
