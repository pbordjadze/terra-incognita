//! The two players' seals, cut as the seal cutters of Ur cut theirs in the Early Dynastic III period (about
//! 2600–2350 BC): soft stone, the drill and the graver, no wheel (`carve.rs`). Each is the unrolled map of
//! its cylinder's surface. What they show is from the cemetery's own seals: the banquet's servants walking
//! with jars (Pu-abi's lapis seal, British Museum 1928,1010.236, has its banquet), and the contest's rampant
//! lion (the period's commonest frieze).
//!
//! Each seal carries one figure four times round, in four poses one after another, so a frieze rolled
//! from it is a procession that walks or claws as it goes: the seal is rolled a quarter turn, one figure,
//! for each piece its player bears off (`table.rs`, `scene.wgsl`). The poses are a drawing of this toy's,
//! after the period's figures; no seal of Ur is known to have been cut so.

use crate::carve::Stone;
use std::f32::consts::TAU;

/// The seal's map: round its circumference, and along its height (pixels).
pub const AROUND: usize = 512;
pub const TALL: usize = 288;
/// The poses round it.
pub const POSES: usize = 4;
/// One pose's width on the map.
pub const SLOT: f32 = AROUND as f32 / POSES as f32;

/// Which seal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    /// Servants walking to the banquet, a jar held on the head.
    Servant,
    /// A lion rampant, clawing.
    Lion,
}

/// A seal cut whole: its four poses and the border lines of its two ends.
pub fn cut(m: Motif) -> Stone {
    let mut s = Stone::new(AROUND, TALL, true);
    // the cylinder's two ends, ringed with a cut line each, and the ground line the figures stand on
    s.graver([0.0, 9.0], [AROUND as f32 + 20.0, 9.0], 5.0, 0.35);
    s.graver(
        [0.0, TALL as f32 - 9.0],
        [AROUND as f32 + 20.0, TALL as f32 - 9.0],
        5.0,
        0.35,
    );
    for k in 0..POSES {
        let ox = k as f32 * SLOT;
        // pose k of the cycle; the poses run backward along the map so the frieze, stepped forward a pose
        // at a time, plays forward at each place (lib.rs)
        let phase = ((POSES - k) % POSES) as f32 / POSES as f32;
        match m {
            Motif::Servant => servant(&mut s, ox, phase),
            Motif::Lion => lion(&mut s, ox, phase),
        }
    }
    // the stone's own polish: a faint unevenness the clay picks up
    let mut seed = match m {
        Motif::Servant => 0x5EA1u32,
        Motif::Lion => 0x11015u32,
    };
    for d in s.depth.iter_mut() {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        *d += (seed >> 24) as f32 / 255.0 * 0.012;
    }
    s
}

fn p(ox: f32, x: f32, y: f32) -> [f32; 2] {
    [ox + x, y]
}

/// Shifts a shape to its slot.
fn at(ox: f32, dy: f32, pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    pts.iter().map(|q| [ox + q[0], q[1] + dy]).collect()
}

/// A servant walking right, a jar on the head steadied by one hand, the other carrying a cup, in the
/// tufted skirt (kaunakes) of the period, its locks in rows.
fn servant(s: &mut Stone, ox: f32, phase: f32) {
    let a = (phase * TAU).sin();
    let bob = -3.0 * (phase * TAU * 2.0).cos();
    let y = |v: f32| v + bob;
    // the jar: gouged, its lip cut
    s.gouge(p(ox, 64.0, y(25.0)), 16.0, 11.0, 0.0, 0.8);
    s.graver(p(ox, 54.0, y(13.0)), p(ox, 74.0, y(13.0)), 4.0, 0.75);
    // the head drilled, the big nose gouged forward, the eye a smaller deeper pit
    s.drill(p(ox, 64.0, y(54.0)), 13.0, 0.95);
    s.gouge(p(ox, 77.0, y(57.0)), 9.0, 4.5, 0.35, 0.9);
    s.drill(p(ox, 69.0, y(50.0)), 3.5, 1.0);
    s.graver(p(ox, 63.0, y(66.0)), p(ox, 63.0, y(76.0)), 9.0, 0.85);
    // the body: broad shoulders tapering to the waist
    s.hollow(
        &at(
            ox,
            bob,
            &[[48.0, 76.0], [82.0, 78.0], [72.0, 126.0], [56.0, 126.0]],
        ),
        6.0,
        0.9,
    );
    // the arm up to the jar, and the other forward with a cup
    s.stroke(
        &[
            [ox + 50.0, y(80.0), 8.0],
            [ox + 40.0, y(56.0), 7.0],
            [ox + 50.0, y(32.0), 6.0],
        ],
        0.8,
    );
    s.stroke(
        &[
            [ox + 80.0, y(82.0), 8.0],
            [ox + 96.0, y(102.0 - 4.0 * a), 7.0],
            [ox + 106.0, y(92.0 - 5.0 * a), 6.0],
        ],
        0.8,
    );
    s.gouge(p(ox, 110.0, y(84.0 - 5.0 * a)), 6.0, 8.0, 0.0, 0.75);
    // the skirt: a flared hollow from the waist to below the knee...
    s.hollow(
        &at(
            ox,
            bob,
            &[[54.0, 122.0], [76.0, 122.0], [94.0, 214.0], [40.0, 214.0]],
        ),
        5.0,
        0.78,
    );
    // ...its locks hanging in four rows, each cut deeper with the graver
    for row in 0..4 {
        let top = 130.0 + row as f32 * 22.0;
        let half = 13.0 + row as f32 * 6.5;
        let mid = 65.0 + row as f32 * 1.5;
        let n = 4 + row;
        for k in 0..n {
            let tx = mid - half + (k as f32 + 0.5) * (2.0 * half / n as f32);
            s.graver(p(ox, tx, y(top)), p(ox, tx + 2.0, y(top + 19.0)), 4.0, 1.0);
        }
    }
    // the legs: from under the skirt to the feet, swinging in the walk
    for (side, k) in [(1.0f32, 1.0f32), (-1.0, 0.85)] {
        let swing = 0.42 * a * side;
        let hip = [66.0, 210.0];
        let knee = [hip[0] + 26.0 * swing.sin(), hip[1] + 28.0];
        let foot = [knee[0] + 30.0 * (swing * 1.2).sin(), 268.0];
        s.stroke(
            &[
                [ox + hip[0], y(hip[1]), 9.0 * k],
                [ox + knee[0], y(knee[1]), 8.0 * k],
                [ox + foot[0], foot[1] - 3.0, 7.0 * k],
            ],
            0.85 * k,
        );
        s.graver(
            p(ox, foot[0] - 3.0, foot[1] - 2.0),
            p(ox, foot[0] + 13.0, foot[1] - 1.0),
            5.0,
            0.8 * k,
        );
    }
}

/// A lion rampant, facing right: upright on its hind legs, forepaws clawing, jaws opening, tail up.
fn lion(s: &mut Stone, ox: f32, phase: f32) {
    let a = (phase * TAU).sin();
    let c = (phase * TAU).cos();
    let lean = 4.0 * a;
    // the body: hindquarters low, shoulders high and forward
    s.hollow(
        &at(
            ox,
            0.0,
            &[
                [34.0, 208.0],
                [62.0, 216.0],
                [76.0, 170.0],
                [96.0 + lean, 122.0],
                [86.0 + lean, 92.0],
                [58.0 + lean, 100.0],
                [40.0, 160.0],
            ],
        ),
        8.0,
        0.9,
    );
    // the head: drilled, the muzzle gouged, the eye a pit, the jaws two graver lines opening
    let head = [84.0 + lean, 70.0];
    s.drill(p(ox, head[0], head[1]), 18.0, 0.95);
    s.gouge(p(ox, head[0] + 19.0, head[1] + 4.0), 12.0, 8.0, 0.15, 0.9);
    s.drill(p(ox, head[0] + 7.0, head[1] - 7.0), 4.0, 1.0);
    let open = 0.3 + 0.3 * (0.5 + 0.5 * c);
    let jaw = [head[0] + 28.0, head[1] + 9.0];
    s.graver(
        p(ox, jaw[0] - 8.0, jaw[1] + 2.0),
        p(ox, jaw[0] + 6.0 * open.cos(), jaw[1] + 14.0 * open.sin()),
        5.0,
        0.85,
    );
    // the mane: locks in two rings round the head and down over the shoulders
    for ring in 0..2 {
        let r0 = 17.0 + ring as f32 * 9.0;
        for k in 0..13 {
            let t = k as f32 / 12.0;
            let ang = 1.6 + t * 3.1 + ring as f32 * 0.12;
            let base = [head[0] + r0 * ang.cos(), head[1] + r0 * ang.sin()];
            let tip = [base[0] + 11.0 * ang.cos(), base[1] + 11.0 * ang.sin() + 4.0];
            s.graver(p(ox, base[0], base[1]), p(ox, tip[0], tip[1]), 5.0, 0.8);
        }
    }
    // the forelegs reach and claw, one ahead of the other
    for (side, k) in [(0.0f32, 1.0f32), (0.5, 0.85)] {
        let ph = ((phase + side) * TAU).sin();
        let shoulder = [86.0 + lean, 112.0];
        let elbow = [shoulder[0] + 16.0, shoulder[1] + 8.0 + 8.0 * ph];
        let paw = [elbow[0] + 12.0, elbow[1] - 22.0 - 12.0 * ph];
        s.stroke(
            &[
                [ox + shoulder[0], shoulder[1], 11.0 * k],
                [ox + elbow[0], elbow[1], 8.0 * k],
                [ox + paw[0], paw[1], 7.0 * k],
            ],
            0.85 * k,
        );
        s.drill(p(ox, paw[0], paw[1]), 5.5, 0.85 * k);
        for cl in 0..3 {
            let ang = -1.3 + cl as f32 * 0.55;
            s.graver(
                p(ox, paw[0], paw[1]),
                p(ox, paw[0] + 9.0 * ang.cos(), paw[1] + 9.0 * ang.sin()),
                3.0,
                0.8 * k,
            );
        }
    }
    // the hind legs, braced on the ground line
    for (side, k) in [(1.0f32, 1.0f32), (-1.0, 0.85)] {
        let hip = [50.0, 200.0];
        let knee = [hip[0] + 20.0 + 5.0 * side * a, 230.0];
        let hock = [knee[0] - 16.0, 252.0];
        let foot = [hock[0] + 16.0 + 6.0 * side, 268.0];
        s.stroke(
            &[
                [ox + hip[0], hip[1], 15.0 * k],
                [ox + knee[0], knee[1], 9.0 * k],
                [ox + hock[0], hock[1], 7.0 * k],
                [ox + foot[0], foot[1], 7.0 * k],
            ],
            0.85 * k,
        );
    }
    // the tail: up behind in an S, its tuft drilled
    let sway = 7.0 * c;
    s.curve(
        p(ox, 36.0, 196.0),
        p(ox, 4.0 + sway, 168.0),
        p(ox, 20.0 + sway, 104.0),
        7.0,
        0.8,
        14,
    );
    s.drill(p(ox, 20.0 + sway, 98.0), 7.0, 0.8);
}

/// The banqueter's sealing's size: across and up (pixels).
pub const FIGURE: [usize; 2] = [192, 288];

/// The toy's player, as the banquet seals of the royal cemetery show the feasters: a man seated on a
/// stool, facing right, his cup raised, in the tufted skirt, his head shaven. Cut on a flat block (a stamp
/// rather than a cylinder, it does not wrap), for the clay tag at an end the toy plays.
pub fn banqueter() -> Stone {
    let [w, h] = [FIGURE[0] as f32, FIGURE[1] as f32];
    let mut s = Stone::new(FIGURE[0], FIGURE[1], false);
    // the ground line under the stool's feet
    s.graver([10.0, h - 18.0], [w - 10.0, h - 18.0], 5.0, 0.4);
    // the head drilled, the nose gouged forward, the large eye drilled deep
    s.drill([92.0, 62.0], 17.0, 0.95);
    s.gouge([110.0, 66.0], 10.0, 5.0, 0.3, 0.9);
    s.drill([99.0, 57.0], 4.5, 1.0);
    s.graver([90.0, 80.0], [90.0, 94.0], 11.0, 0.85);
    // the upper body, broad shoulders to the waist, leaning a little toward his cup
    s.hollow(
        &[[66.0, 92.0], [114.0, 96.0], [104.0, 152.0], [72.0, 152.0]],
        7.0,
        0.9,
    );
    // the arm raised, the cup held out before his face
    s.stroke(
        &[
            [110.0, 102.0, 10.0],
            [134.0, 120.0, 8.0],
            [146.0, 92.0, 7.0],
        ],
        0.85,
    );
    s.hollow(
        &[[136.0, 64.0], [160.0, 64.0], [154.0, 88.0], [142.0, 88.0]],
        3.0,
        0.85,
    );
    // the other arm across to the lap
    s.stroke(
        &[[72.0, 104.0, 9.0], [80.0, 136.0, 8.0], [104.0, 150.0, 7.0]],
        0.75,
    );
    // the skirt over the knees, to the shins, its locks cut in rows
    s.hollow(
        &[
            [64.0, 148.0],
            [110.0, 150.0],
            [142.0, 168.0],
            [140.0, 214.0],
            [66.0, 214.0],
        ],
        6.0,
        0.8,
    );
    for row in 0..3 {
        let top = 160.0 + row as f32 * 18.0;
        let n = 5 + row;
        for k in 0..n {
            let x = 72.0 + (k as f32 + 0.5) * (64.0 + 4.0 * row as f32) / n as f32;
            s.graver([x, top], [x + 2.0, top + 15.0], 4.0, 1.0);
        }
    }
    // the shins and feet
    s.stroke(
        &[
            [122.0, 212.0, 9.0],
            [126.0, 250.0, 8.0],
            [140.0, 262.0, 6.0],
        ],
        0.8,
    );
    // the stool: its seat and crossed legs
    s.graver([40.0, 206.0], [78.0, 206.0], 8.0, 0.85);
    s.graver([44.0, 208.0], [72.0, h - 20.0], 6.0, 0.8);
    s.graver([74.0, 208.0], [46.0, h - 20.0], 6.0, 0.8);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_seal_is_cut_with_four_figures() {
        for m in [Motif::Servant, Motif::Lion] {
            let s = cut(m);
            assert_eq!((s.w, s.h), (AROUND, TALL));
            // each slot has deep cuts (a figure), and the slots differ (the poses)
            let slot_cut = |k: usize| -> f32 {
                let x0 = k * SLOT as usize;
                (x0..x0 + SLOT as usize)
                    .flat_map(|x| (20..TALL - 20).map(move |y| (x, y)))
                    .map(|(x, y)| s.at(x, y))
                    .sum()
            };
            for k in 0..POSES {
                assert!(slot_cut(k) > 1500.0, "{m:?} slot {k}: {}", slot_cut(k));
            }
            let same = (0..AROUND / POSES)
                .flat_map(|x| (0..TALL).map(move |y| (x, y)))
                .filter(|&(x, y)| (s.at(x, y) - s.at(x + SLOT as usize, y)).abs() > 0.2)
                .count();
            assert!(same > 200, "{m:?}: poses alike");
            assert!(s.depth.iter().all(|d| d.is_finite() && *d <= 1.1));
        }
    }

    #[test]
    fn the_banqueter_is_cut_whole() {
        let s = banqueter();
        let cut: f32 = s.depth.iter().sum();
        assert!(cut > 3000.0, "{cut}");
        // nothing cut past the block's edges
        assert!((0..FIGURE[1]).all(|y| s.at(0, y) < 0.05 && s.at(FIGURE[0] - 1, y) < 0.05));
    }
}
