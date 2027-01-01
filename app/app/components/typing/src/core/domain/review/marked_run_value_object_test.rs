use super::{MarkedRunValueObject, PlaceMarkEnum};

#[test]
fn neighbours_of_the_same_mark_are_one_run() {
    let places = [
        ('a', PlaceMarkEnum::Right),
        ('b', PlaceMarkEnum::Right),
        ('c', PlaceMarkEnum::Wrong),
        ('d', PlaceMarkEnum::Right),
    ];

    let runs = MarkedRunValueObject::join(places);

    let letters: Vec<&str> = runs.iter().map(|run| run.letters.as_str()).collect();
    assert_eq!(letters, ["ab", "c", "d"]);
    assert_eq!(MarkedRunValueObject::join([]), []);
}
