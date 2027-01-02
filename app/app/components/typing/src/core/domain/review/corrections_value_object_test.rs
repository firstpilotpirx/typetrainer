use super::CorrectionsValueObject;

#[test]
fn the_numbers_of_tests_add_up() {
    let mut sum = CorrectionsValueObject {
        mistakes: 5,
        corrected: 4,
        erased: 7,
        time_ms: 3_000,
        counted_ms: 60_000,
    };

    sum.add(CorrectionsValueObject {
        mistakes: 3,
        corrected: 1,
        erased: 2,
        time_ms: 6_000,
        counted_ms: 30_000,
    });

    assert_eq!((sum.mistakes, sum.corrected, sum.left()), (8, 5, 3));
    assert_eq!((sum.erased, sum.time_ms, sum.share()), (9, 9_000, 10_000));
}

#[test]
fn no_time_has_no_share() {
    assert_eq!(CorrectionsValueObject::default().share(), 0);
}
