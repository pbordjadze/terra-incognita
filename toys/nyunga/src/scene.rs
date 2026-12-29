//! Where things sit: each player's mbira in its deze, laid in that player's own frame (`toy_kit::seats`:
//! x across from their left, y from their edge inward), in units of the instrument's scale (`unit`), x from
//! the seat's middle. The same numbers go to the picture (`set.wgsl`, through the field) and to the
//! fingers, so a key is touched where it is drawn.

use crate::music::KEYS;

/// A key's place: its middle across, its width, the tip's distance from the player's edge, and whether it
/// is on the upper manual.
#[derive(Clone, Copy, Debug)]
pub struct KeyAt {
    pub x: f64,
    pub w: f64,
    pub tip: f64,
    pub upper: bool,
}

/// The bridge the keys bend over, and where the upper manual's touch zone starts.
pub const BRIDGE: f64 = 0.60;
pub const UPPER_FROM: f64 = 0.31;
/// The board's half width and its near and far ends.
pub const BOARD: [f64; 3] = [0.34, 0.08, 0.92];
/// The gourd: its middle's distance from the edge and its radius.
pub const GOURD: [f64; 2] = [0.52, 0.47];

/// Key `k` (0..15, Maraire's number less one).
pub fn key_at(k: usize) -> KeyAt {
    let (n, upper, semis) = KEYS[k];
    if upper {
        let j = (n as f64 - 2.0) / 2.0;
        KeyAt {
            x: -0.2315 + j * 0.077,
            w: 0.028,
            tip: 0.36 + 0.004 * (semis as f64 - 19.0),
            upper: true,
        }
    } else {
        let i = (n as f64 - 1.0) / 2.0;
        KeyAt {
            x: -0.27 + i * 0.077,
            w: 0.044,
            tip: 0.11 + 0.009 * semis as f64,
            upper: false,
        }
    }
}

/// The key under a point of the seat's own frame (in units, x from the middle), if any.
pub fn key_under(q: [f64; 2]) -> Option<usize> {
    let [x, y] = q;
    if x.abs() > BOARD[0] + 0.02 || !(0.0..BRIDGE + 0.04).contains(&y) {
        return None;
    }
    let upper = y > UPPER_FROM;
    (0..15)
        .filter(|&k| key_at(k).upper == upper)
        .min_by(|&a, &b| {
            let da = (key_at(a).x - x).abs();
            let db = (key_at(b).x - x).abs();
            da.total_cmp(&db)
        })
}

/// What a point of a seat's frame touches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    Key(usize),
    /// the board behind the keys, or the gourd: a knuckle's knock
    Wood,
    /// the floor between: the hosho lying there
    Floor,
}

pub fn zone(q: [f64; 2]) -> Zone {
    if let Some(k) = key_under(q) {
        return Zone::Key(k);
    }
    let [x, y] = q;
    let on_board = x.abs() < BOARD[0] && (BOARD[1]..BOARD[2]).contains(&y);
    let on_gourd = (x * x + (y - GOURD[0]).powi(2)).sqrt() < GOURD[1];
    if on_board || on_gourd {
        Zone::Wood
    } else {
        Zone::Floor
    }
}

/// The finger that plays key `k`: 0 the left thumb, 1 the right thumb, 2 the right index finger.
pub fn finger_of(k: usize) -> usize {
    let (n, upper, _) = KEYS[k];
    match (upper, n) {
        (false, ..=7) | (true, ..=6) => 0,
        (false, _) => 1,
        (true, _) => 2,
    }
}

/// The instrument's unit (points) in a seat `size` points (across, deep): it fills the width, and the
/// gourd fits the depth.
pub fn unit(size: [f64; 2]) -> f64 {
    size[0].min(size[1] / 1.0).max(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_is_found_where_it_is_drawn() {
        for k in 0..15 {
            let a = key_at(k);
            let y = if a.upper {
                a.tip + 0.04
            } else {
                a.tip.min(UPPER_FROM) - 0.05
            };
            assert_eq!(key_under([a.x, y]), Some(k), "key {}", k + 1);
        }
    }

    #[test]
    fn the_lowest_key_is_the_longest_and_the_keys_stay_on_the_board() {
        let low = key_at(crate::music::key(9));
        for k in 0..15 {
            let a = key_at(k);
            assert!(a.tip >= low.tip);
            assert!(a.x.abs() + a.w / 2.0 < BOARD[0]);
        }
    }
}
