//! The positions the switches set out while the toy plays itself, one for each rule.

use crate::game::Move;

/// Positions that show each rule at work, and the move that shows it (with the rule on, and off): south to
/// move, every one 48 seeds.
pub const LESSONS: [([u8; 12], [u8; 2], Move, Move); 4] = [
    // a house of thirteen: its sowing passes over the emptied house, or drops a seed back in it
    (
        [1, 2, 0, 1, 0, 13, 3, 2, 4, 1, 2, 3],
        [8, 8],
        Move(5),
        Move(5),
    ),
    // three seeds making 2, 2 and 3: all three houses taken, or the last alone
    (
        [2, 3, 1, 2, 0, 3, 1, 1, 2, 4, 4, 4],
        [10, 11],
        Move(5),
        Move(5),
    ),
    // a capture of every seed north has: given up, or taken
    (
        [1, 2, 0, 3, 0, 2, 1, 2, 0, 0, 0, 0],
        [18, 19],
        Move(5),
        Move(5),
    ),
    // north has none: only the house that reaches them may be sown, or one that doesn't, and it ends
    (
        [3, 0, 4, 0, 1, 0, 0, 0, 0, 0, 0, 0],
        [20, 20],
        Move(2),
        Move(0),
    ),
];
