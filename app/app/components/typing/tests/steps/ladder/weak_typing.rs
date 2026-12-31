//! Made-up typing with known mistakes.

use crate::TypingWorld;
use crate::steps::typed_text::{Part, finish_text};

/// How often a letter is typed right so that a few mistakes in other pieces do not make it weak.
pub(super) const OFTEN: usize = 100;

/// Three mistakes of every kind. The first letter of a piece is wrong, and it is typed right often
/// enough elsewhere to be no weak letter itself.
pub(super) async fn mistype_nine(world: &mut TypingWorld) {
    let mut parts: Vec<Part<'_>> = vec![
        ("k", "k", 10),
        ("k", "x", 10),
        ("w", "w", 12),
        ("w", "x", 8),
        ("z", "z", 14),
        ("z", "x", 6),
        ("ob", "ob", 5),
        ("ob", "xb", 5),
        ("gh", "gh", 6),
        ("gh", "xh", 4),
        ("ou", "ou", 7),
        ("ou", "xu", 3),
        ("river", "river", 1),
        ("river", "xiver", 3),
        ("table", "table", 2),
        ("table", "xable", 2),
        ("music", "music", 3),
        ("music", "xusic", 1),
    ];
    parts.extend(["g", "r", "t", "m", "o", "o"].map(|letter| (letter, letter, OFTEN)));
    finish_text(world, 1, &parts).await;
}
