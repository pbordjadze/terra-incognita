//! One picture of the disc, painted whole: the stone floor round the lamp in the dusk at Uluwatu, the sea's
//! crests and the last of the sunset in its outer band, the lamp and its fire at the centre, the circle's
//! three rows of men, and the card's margin with its slits and the tally of passages that reached the top.
//! Each picture is a new painting from the chant as it stands (`State`), as each of a disc's pictures was
//! painted in turn; its slits are painted on it, and the mirror's view (`mirror.wgsl`) does the rest.

use crate::game::{Seats, SEATS};
use crate::hand::{
    Figure, Hand, CARMINE, GAMBOGE, INDIGO, PRUSSIAN, SEPIA, SIENNA, UMBER, VERMILION, WHITE,
};
use crate::men::{man, Pose};
use std::f64::consts::TAU;

/// The slits round the rim: the disc's pictures a turn.
pub const SLITS: usize = 16;
/// The painted scene's edge, and the slits' band (fractions of the radius).
pub const SCENE: f64 = 0.885;
pub const SLIT_BAND: [f64; 2] = [0.93, 0.99];
/// The rows: radius, men in the row, a man's height (fractions of the radius).
pub const ROWS: [(f64, usize, f64); 2] = [(0.44, 16, 0.2), (0.69, 24, 0.27)];
/// The most passages the margin keeps a flame for.
pub const TALLY: usize = SLITS;

/// What one picture shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// each arc's arms (0..1), how true it's kept, whether a person keeps it
    pub lift: [f64; SEATS],
    pub kept: [f64; SEATS],
    pub person: [bool; SEATS],
    /// the fire's answer toward each arc (0..1)
    pub answer: [f64; SEATS],
    /// arcs gone quiet (dropped, nobody chanting them)
    pub quiet: [bool; SEATS],
    /// the fire (0..1)
    pub fire: f64,
    /// the circle's sway (radians of its slow cycle)
    pub sway: f64,
    /// the end of a passage: everyone's arms (0..1), then lying back (0..1)
    pub all_up: f64,
    pub back: f64,
    /// passages that reached the top
    pub tally: usize,
    /// the picture's number (its seed)
    pub picture: u64,
}

/// The seat an angle on the disc belongs to.
fn seat_of(angle: f64) -> usize {
    let k = ((angle - TAU * 0.25) / TAU * SEATS as f64).round();
    (k as i64).rem_euclid(SEATS as i64) as usize
}

/// The night, the floor and its firelight, the sea band.
fn ground(h: &mut Hand, s: &State) {
    let c = [h.centre[0] as f32, h.centre[1] as f32];
    let r = h.px(SCENE);
    // dusk over everything, deepest at the outside
    h.flood(c, r, 2.0, INDIGO, 0.96);
    h.flood(c, h.px(0.8), h.px(0.08), PRUSSIAN, 0.55);
    // the amphitheatre's floor round the lamp, in sepia, warmed by the fire
    h.flood(c, h.px(0.74), h.px(0.05), UMBER, 0.75);
    let warm = 0.25 + 0.75 * s.fire;
    for (k, &(rr, col, a)) in [
        (0.72, SEPIA, 0.35),
        (0.55, SIENNA, 0.35),
        (0.38, VERMILION, 0.25),
        (0.22, GAMBOGE, 0.3),
    ]
    .iter()
    .enumerate()
    {
        let rr = rr * (0.55 + 0.45 * warm) * (1.0 + 0.02 * h.rng.signed());
        let soft = h.px(0.08 + 0.03 * k as f64);
        h.flood(c, h.px(rr), soft, col, (a * warm) as f32);
    }
    // the outer band: the sea under the cliff, and the sunset's last red to the west (the disc's top)
    let west = TAU * 0.75;
    h.band(0.76, SCENE, 0.0, TAU, PRUSSIAN, 0.55);
    for k in 0..24 {
        let a = west + (k as f64 - 11.5) / 24.0 * 1.9;
        let fade = 1.0 - ((k as f64 - 11.5) / 12.0).abs();
        h.band(0.81, SCENE, a, a + 0.09, CARMINE, (0.32 * fade) as f32);
        h.band(
            0.845,
            SCENE,
            a,
            a + 0.09,
            GAMBOGE,
            (0.28 * fade * fade) as f32,
        );
    }
    // crests: short white strokes along the band, more toward the sunset
    for k in 0..70 {
        let a = TAU * (k as f64 + 0.5 * h.rng.unit()) / 70.0;
        let rr = 0.775 + 0.07 * h.rng.unit();
        let len = 0.035 + 0.03 * h.rng.unit();
        let p = h.polar(a, rr);
        let dr = 0.004 * h.rng.signed();
        let q = h.polar(a + len / rr, rr + dr);
        let w = h.px(0.0028);
        let al = 0.55 + 0.3 * h.rng.unit() as f32;
        h.wash(p, q, w, WHITE, al);
    }
    // the first stars, east
    for k in 0..14 {
        let a = TAU * 0.25 + (k as f64 / 14.0 - 0.5) * 2.2 + 0.05 * h.rng.signed();
        let rr = 0.79 + 0.08 * h.rng.unit();
        let p = h.polar(a, rr);
        let sz = 0.0035 + 0.003 * h.rng.unit();
        let rr = h.px(sz);
        h.blot(p, rr, WHITE, 0.85);
    }
}

/// The lamp at the centre and its fire, as tall as the chant has made it.
fn fire(h: &mut Hand, s: &State) {
    let c = [h.centre[0] as f32, h.centre[1] as f32];
    let heat = s.fire.clamp(0.0, 1.0);
    let tongues = 11;
    let base = 0.05;
    for layer in 0..3 {
        let (col, wide, reach, alpha) = match layer {
            0 => (VERMILION, 1.0, 1.0, 0.85),
            1 => (GAMBOGE, 0.62, 0.78, 0.9),
            _ => (WHITE, 0.3, 0.45, 0.85),
        };
        h.misregister(1.6);
        for k in 0..tongues {
            let a0 = TAU * (k as f64 + 0.3 * h.rng.signed()) / tongues as f64;
            let len = (0.05 + 0.26 * heat) * (0.75 + 0.5 * h.rng.unit()) * reach;
            let bend = 0.35 * h.rng.signed();
            let mut last = h.polar(a0, base * 0.4);
            let n = 5;
            for j in 1..=n {
                let u = j as f64 / n as f64;
                let rr = base * 0.4 + len * u + base * 0.5 * u;
                let a = a0 + bend * u * u;
                let p = h.polar(a, rr);
                let w = h.px((0.032 * wide) * (1.0 - 0.8 * u) * (0.8 + 0.4 * heat));
                h.wash(last, p, w, col, alpha);
                last = p;
            }
            if layer == 0 {
                // a carmine tip, where the flame goes dark
                let rr = base * 0.4 + len * 1.12 + base * 0.5;
                let p = h.polar(a0 + bend, rr);
                h.wash(last, p, h.px(0.006), CARMINE, 0.7);
            }
        }
    }
    // a true call answered: a tongue thrown out toward the arc that made it
    for seat in 0..SEATS {
        let k = s.answer[seat];
        if k < 0.05 {
            continue;
        }
        let a0 = Seats::angle(seat) + 0.12 * h.rng.signed();
        let len = (0.14 + 0.2 * heat) * k;
        for (col, wide, reach) in [(VERMILION, 1.0, 1.0), (GAMBOGE, 0.55, 0.8)] {
            let mut last = h.polar(a0, base * 0.6);
            for j in 1..=4 {
                let u = j as f64 / 4.0;
                let wob = 0.1 * u * h.rng.signed();
                let p = h.polar(a0 + wob, base + len * reach * u + 0.1 * u);
                h.wash(last, p, h.px(0.03 * wide * (1.0 - 0.75 * u)), col, 0.85);
                last = p;
            }
        }
    }
    // the lamp itself: its stone base and the oil's dark pool, inked
    h.misregister(1.0);
    h.blot(c, h.px(0.045), UMBER, 0.95);
    h.ink(c, c, h.px(0.046), 0.25);
    h.blot(c, h.px(0.03), GAMBOGE, 0.9);
    h.blot(c, h.px(0.015), WHITE, 0.95);
    // sparks thrown out when it's high
    let sparks = (heat * heat * 26.0) as usize;
    for _ in 0..sparks {
        let a = h.rng.unit() * TAU;
        let rr = 0.12 + 0.3 * h.rng.unit() * heat;
        let p = h.polar(a, rr);
        let col = if h.rng.unit() < 0.5 {
            GAMBOGE
        } else {
            VERMILION
        };
        let sz = 0.003 + 0.003 * h.rng.unit();
        h.blot(p, h.px(sz), col, 0.9);
    }
}

/// The three rows of men, the inner first so the nearer rows overlap them.
fn circle(h: &mut Hand, s: &State) {
    for (row, &(r, n, size)) in ROWS.iter().enumerate() {
        let stagger = if row % 2 == 1 { 0.5 } else { 0.0 };
        for k in 0..n {
            let angle = TAU * (k as f64 + stagger) / n as f64 + TAU * 0.25;
            let seat = seat_of(angle);
            let who = (row * 100 + k) as u64;
            // the circle sways as one, each seat a little behind the last; a kept arc keeps its own time
            let lean = 0.22 * (s.sway + seat as f64 * 0.5).sin();
            let dim = if s.quiet[seat] { 0.45 } else { 1.0 };
            let light = (s.fire * (1.0 - r * 0.6) * dim).clamp(0.0, 1.0);
            let lift = s.lift[seat].max(s.all_up);
            let pose = Pose {
                lift: lift * (0.9 + 0.1 * h.rng.unit()),
                lean,
                back: s.back,
                shake: lift,
                light: (light + 0.15 * s.kept[seat]).min(1.0),
                kept: if s.person[seat] {
                    0.6 + 0.4 * s.kept[seat]
                } else {
                    0.55
                },
            };
            let jit = 0.004 * h.rng.signed();
            let f = Figure {
                angle,
                r: r + jit,
                s: size,
            };
            man(h, f, pose, who);
        }
    }
}

/// The card's margin: its ruled rings, the slits, and a small flame for each passage that reached the
/// top, painted beside a slit.
fn margin(h: &mut Hand, s: &State) {
    h.ring(SCENE, h.px(0.0025), 0.9);
    h.ring(0.9, h.px(0.0012), 0.8);
    h.ring(SLIT_BAND[1] + 0.006, h.px(0.0015), 0.7);
    for k in 0..SLITS {
        let a = TAU * k as f64 / SLITS as f64 + TAU * 0.25;
        let p = h.polar(a, SLIT_BAND[0] + 0.006);
        let q = h.polar(a, SLIT_BAND[1] - 0.006);
        h.ink(p, q, h.px(0.0085), 1.0);
    }
    for k in 0..s.tally.min(TALLY) {
        let a = TAU * (k as f64 + 0.5) / SLITS as f64 + TAU * 0.25;
        let p = h.polar(a, 0.912);
        let q = h.polar(a, 0.925);
        h.misregister(0.8);
        h.wash(p, q, h.px(0.0045), VERMILION, 0.9);
        h.wash(p, h.polar(a, 0.92), h.px(0.0025), GAMBOGE, 0.9);
    }
}

/// Paints the whole picture.
pub fn paint(h: &mut Hand, s: &State) {
    ground(h, s);
    fire(h, s);
    circle(h, s);
    margin(h, s);
}

/// Where the middle of a seat's arc is on screen (px), for the plans and the demo.
pub fn seat_point(seats: &Seats, seat: usize) -> [f64; 2] {
    seats.spot(seat, ROWS[ROWS.len() - 1].0)
}
