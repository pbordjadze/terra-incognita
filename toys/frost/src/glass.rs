//! Where the glass is, and where the frost creeps in from the frame (lib.rs, frost.wgsl's on_glass).

use super::{BAR_AT, FRAME};

/// Whether a point is on the glass of a pane `pane` points across: inside the frame, off the crossbar,
/// out of the help marks' corner (frost.wgsl's on_glass).
pub(crate) fn on_glass(pane: [f64; 2], p: [f64; 2]) -> bool {
    let f = FRAME;
    let [w, h] = pane;
    // (the help marks' corner stays clear: frost.wgsl's on_glass)
    let tx = ((p[0] - (w - 70.0)) / 44.0).clamp(0.0, 1.0);
    let corner = (p[0] - (w - 70.0 + 44.0 * tx)).hypot(p[1] - (h - 34.0)) <= 32.0;
    p[0] >= f
        && p[1] >= f
        && p[0] < w - f
        && p[1] < h - f
        && (p[1] - h * BAR_AT).abs() > 0.5 * f
        && !corner
}

/// Where the frost creeps in from the frame next, from `rand`'s draws (in [0, 1)): None when sixty-four
/// tries find no glass by the frame (a pane too small to have any), never a search without end.
pub(crate) fn creep_at(pane: [f64; 2], mut rand: impl FnMut() -> f64) -> Option<[f64; 2]> {
    let [w, h] = pane;
    let f = FRAME + 1.5;
    for _ in 0..64 {
        let u = rand();
        let v = rand();
        // which edge: the bottom and the crossbar's underside are the wettest
        let e = rand();
        let p = if e < 0.20 {
            [f + u * (w - 2.0 * f), h - f]
        } else if e < 0.30 {
            [f + u * (w - 2.0 * f), h * BAR_AT + 0.5 * FRAME + 1.5]
        } else if e < 0.46 {
            [f + u * (w - 2.0 * f), h * BAR_AT - 0.5 * FRAME - 1.5]
        } else if e < 0.62 {
            [f + u * (w - 2.0 * f), f]
        } else {
            // a side, lower a little more often
            [
                if u < 0.5 { f } else { w - f },
                f + (1.0 - 0.6 * v * v) * (h - 2.0 * f),
            ]
        };
        if on_glass(pane, p) {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pane_too_small_for_glass_finds_no_creep_and_stops() {
        // (the monkey's 1-by-1 window hung here: the search for glass by the frame had no end)
        let mut r = 0.0;
        let mut rand = || {
            r = (r + 0.618_034) % 1.0;
            r
        };
        for pane in [[0.33, 0.33], [1.0, 1.0], [20.0, 600.0], [600.0, 20.0]] {
            assert_eq!(creep_at(pane, &mut rand), None, "{pane:?}");
        }
        for pane in [
            [390.0, 844.0],
            [844.0, 390.0],
            [32.0, 667.0],
            [1024.0, 1366.0],
        ] {
            let p = creep_at(pane, &mut rand).expect("a phone's pane has glass by its frame");
            assert!(on_glass(pane, p), "{pane:?} {p:?}");
        }
    }
}
