//! The rows of rounds won: every seat's marks on the screen, won or to come, at a phone's and an iPad's
//! sizes, held upright and on its side.

use super::*;
use crate::colony::unit;
use crate::game::{rules, SEATS};

const SIZES: [[f64; 2]; 3] = [[393.0, 852.0], [820.0, 1180.0], [1024.0, 1366.0]];

#[test]
fn every_seats_won_marks_lie_on_screen() {
    let first_to = rules().first_to;
    for size in SIZES {
        for size in [size, [size[1], size[0]]] {
            let seats = Seats::facing(SEATS, size);
            let u = unit(size);
            // a pebble's half width, and the camera's lean lifting a raised stone up the picture
            let margin = 0.35 * u;
            for s in 0..SEATS {
                for score in 0..=first_to {
                    let marks = row_marks(seats.seat(s), s, score, first_to, u);
                    assert_eq!(marks.len(), first_to as usize);
                    assert_eq!(marks.iter().filter(|m| m.0).count(), score as usize);
                    for (won, at) in &marks {
                        assert!(!at.is_empty());
                        for p in at {
                            let inside = p[0] >= margin
                                && p[1] >= margin
                                && p[0] <= size[0] - margin
                                && p[1] <= size[1] - margin;
                            assert!(
                                inside,
                                "seat {s} at {size:?}: a pebble of a mark (won {won}) at {p:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn a_won_mark_is_filled() {
    let size = [393.0, 852.0];
    let seats = Seats::facing(SEATS, size);
    let u = unit(size);
    for s in 0..SEATS {
        let marks = row_marks(seats.seat(s), s, 1, 3, u);
        // filled: more pebbles than the outline of a round to come, the same place
        assert!(marks[0].1.len() > marks[1].1.len() + 4);
    }
}

#[test]
fn the_leader_stands_alone_highest() {
    let seats = Seats::facing(SEATS, [393.0, 852.0]);
    let mut c = Colony::new(&seats, [393.0, 852.0], 7);
    for n in &mut c.nests {
        n.clear();
    }
    assert_eq!(leader(&c), None);
    c.nests[2].extend([0, 1, 2]);
    c.nests[1].extend([3, 4]);
    assert_eq!(leader(&c), Some(2));
    c.nests[1].push(5);
    assert_eq!(leader(&c), None);
}
