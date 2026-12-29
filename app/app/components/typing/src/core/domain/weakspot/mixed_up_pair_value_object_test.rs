use std::collections::HashMap;

use super::MixedUpPairValueObject;

#[test]
fn the_four_most_frequent_pairs_are_shown() {
    let pairs = HashMap::from([
        (('a', 's'), 1),
        (('b', 'v'), 2),
        (('E', 'I'), 6),
        ((' ', 'n'), 2),
        (('r', 't'), 3),
        (('q', 'w'), 2),
    ]);

    let shown = |fewest| -> Vec<(char, char, u32)> {
        MixedUpPairValueObject::most_frequent(&pairs, fewest)
            .into_iter()
            .map(|pair| (pair.expected, pair.typed, pair.times))
            .collect()
    };

    assert_eq!(
        shown(2),
        [('E', 'I', 6), ('r', 't', 3), (' ', 'n', 2), ('b', 'v', 2)]
    );
    assert_eq!(shown(6).len(), 1);
}
