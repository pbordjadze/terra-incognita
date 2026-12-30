//! The water's sheet, the first exposure: the pool drawn in wax crayon for the ink to be washed over. The
//! sunlight's net on the sand below (caustics) in pale crayon, the shallows coloured in turquoise, and what
//! the strokes leave: the dark pocket of air a moment under the hands, the crown of spray, the rings
//! running out and crossing, the drops coming down with their own small rings, a hand's wake, and the
//! flowers that float in to a played woman's hands on her pulses.

use crate::band::{Band, Beat, BeatState};
use crate::crayon::{Crayon, Rgb, Rng};
use crate::pool::{Pool, Splash};
use crate::song::Kind;
use std::f64::consts::TAU;

pub const WHITE: Rgb = [0.97, 0.96, 0.9];
pub const PALE: Rgb = [0.98, 0.93, 0.62];
pub const TURQUOISE: Rgb = [0.32, 0.86, 0.78];
pub const DEEP: Rgb = [0.05, 0.07, 0.18];
pub const PETAL: Rgb = [0.99, 0.97, 0.88];
pub const HEART: Rgb = [1.0, 0.8, 0.2];
pub const RED: Rgb = [0.92, 0.16, 0.2];

fn hash(i: i64, j: i64, k: u64) -> f64 {
    let mut r =
        Rng::new((i as u64).wrapping_mul(73_856_093) ^ (j as u64).wrapping_mul(19_349_663) ^ k);
    r.unit()
}

/// The sunlight on the sand: a net of bright cells, drifting slowly as the surface moves, brightest in the
/// shallows.
fn caustics(c: &mut Crayon, size: [f64; 2], t: f64) {
    let cell = 36.0;
    let mid = [size[0] * 0.5, size[1] * 0.5];
    let reach = size[0].min(size[1]) * 0.75;
    let nx = (size[0] / cell).ceil() as i64 + 1;
    let ny = (size[1] / cell).ceil() as i64 + 1;
    for j in -1..ny {
        for i in -1..nx {
            let h = hash(i, j, 1);
            let cx = (i as f64 + 0.5 + 0.4 * (hash(i, j, 2) - 0.5)) * cell
                + 5.0 * (t * 0.23 + h * 9.0).sin();
            let cy = (j as f64 + 0.5 + 0.4 * (hash(i, j, 3) - 0.5)) * cell
                + 4.0 * (t * 0.19 + h * 7.0).cos();
            let d = ((cx - mid[0]).hypot(cy - mid[1]) / reach).min(1.4);
            let press = 0.5 - 0.3 * d;
            if press <= 0.05 {
                continue;
            }
            let r = cell * (0.38 + 0.08 * h);
            let ph = t * (0.6 + 0.3 * h) + h * TAU;
            let mut pts = [[0.0; 2]; 13];
            for (k, p) in pts.iter_mut().enumerate() {
                let a = k as f64 / 12.0 * TAU + h;
                let rr = r * (1.0 + 0.16 * (3.0 * a + ph).sin() + 0.08 * (5.0 * a - ph).cos());
                *p = [cx + rr * a.cos(), cy + rr * a.sin()];
            }
            c.path(&pts, 1.4, PALE, press);
        }
    }
}

/// The shallows: turquoise crayon coloured in over the sand, lighter toward the middle where the women
/// stand round it, its edge ragged where the sand drops away.
fn shallows(c: &mut Crayon, size: [f64; 2]) {
    let mid = [size[0] * 0.5, size[1] * 0.5];
    let r = size[0].min(size[1]) * 0.42 + size[0].max(size[1]) * 0.1;
    let ax = [size[0] * 0.5 / r.max(1.0), size[1] * 0.5 / r.max(1.0)];
    for k in 0..9 {
        let a = k as f64 / 9.0 * TAU + 0.4;
        let off = 0.45 * r;
        let at = [
            mid[0] + off * a.cos() * ax[0].min(1.2),
            mid[1] + off * a.sin() * ax[1].min(1.6),
        ];
        c.fill(
            at,
            r * (0.5 + 0.1 * hash(k, 0, 9)),
            TURQUOISE,
            0.22,
            a * 2.0,
        );
    }
    c.fill(mid, r * 0.75, TURQUOISE, 0.28, -0.5);
    c.fill(mid, r * 0.45, TURQUOISE, 0.24, 0.7);
}

/// Each woman's own colour, the crayon her marks on the water are made in and her flowers: the bottom
/// woman's plunge coral, the right one's slap yellow, the top one's cupped slap pink, the left one's
/// scoop green (invented, so the four parts can be told apart). The yellow and the green are deep, strong
/// crayon, darker than the turquoise, so they hold on it as the coral and the pink do.
pub const HER: [Rgb; 4] = [
    [1.0, 0.5, 0.36],
    [0.96, 0.7, 0.0],
    [0.98, 0.5, 0.84],
    [0.1, 0.56, 0.12],
];

/// Across her shoulders (unit), from her "toward the middle".
fn across(up: [f64; 2]) -> [f64; 2] {
    [-up[1], up[0]]
}

fn add(a: [f64; 2], d: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + d[0] * k, a[1] + d[1] * k]
}

/// An ellipse of crayon, `r[0]` along `ax` and `r[1]` across it, broken where the crayon skipped.
fn ellipse(c: &mut Crayon, at: [f64; 2], ax: [f64; 2], r: [f64; 2], w: f64, col: Rgb, press: f64) {
    let [rx, ry] = r;
    if !(rx.is_finite() && ry.is_finite() && rx > 0.5) || press <= 0.01 {
        return;
    }
    let n = ((rx + ry) * 0.25) as usize;
    let n = n.clamp(10, 40);
    let by = across(ax);
    let pt = |a: f64| add(add(at, ax, rx * a.cos()), by, ry * a.sin());
    for i in 0..n {
        if i % 7 == 3 {
            continue;
        }
        let a0 = i as f64 / n as f64 * TAU;
        let a1 = (i as f64 + 1.08) / n as f64 * TAU;
        c.line(pt(a0), pt(a1), w, col, press);
    }
}

/// One stroke's marks on the water at `t`: each stroke its own (a plunge's deep hole and the jet that
/// follows it, a slap's flat sheet thrown sideways, a cupped slap's tight hollow ring, a scoop's arc of
/// drops), in its woman's colour.
fn splash(c: &mut Crayon, s: &Splash, t: f64) {
    let age = s.age(t);
    if age < 0.0 {
        return;
    }
    let air = if s.air { 1.0 } else { 0.35 };
    let big = if s.big { 1.5 } else { 1.0 };
    let her = HER[s.seat.min(3)];
    match s.kind {
        Kind::Plunge => plunge(c, s, age, big, air, her),
        Kind::Slap => slap(c, s, age, big, air, her),
        Kind::Cup => cup(c, s, age, big, air, her),
        Kind::Scoop => scoop(c, s, age, big, air, her),
    }
}

/// The plunge: a deep dark hole opening under both hands, its lip in her colour, closing on itself and
/// throwing up a jet; two slow heavy rings.
fn plunge(c: &mut Crayon, s: &Splash, age: f64, big: f64, air: f64, her: Rgb) {
    let a = s.at;
    let open = 0.32;
    if age < open {
        let u = age / open;
        // opens fast, closes slower
        let r = 16.0 * big * air * (u * 4.0).min(1.0) * (1.0 - u * u).max(0.0);
        c.fill(a, r, DEEP, 0.98, 0.3);
        c.ring(a, r + 3.0, 3.4, her, 0.95, 0.08);
    }
    // the jet the closed hole throws up: a white column seen from above, rising and falling
    let jet = age - open * 0.8;
    if (0.0..0.35).contains(&jet) && air > 0.5 {
        let u = jet / 0.35;
        let r = 9.0 * big * (std::f64::consts::PI * u).sin();
        c.fill(a, r, WHITE, 0.95, 0.1);
        c.line(a, a, r * 0.6, her, 0.9);
    }
    rings(c, s, age, 12.0 * big, 28.0, 3.0, her, 2);
    let mut r = Rng::new((s.t0 * 1000.0) as u64 ^ 7);
    for _ in 0..4 {
        let ang = r.unit() * TAU;
        let far = (24.0 + 30.0 * r.unit()) * big;
        drop(
            c,
            a,
            [ang.cos(), ang.sin()],
            far,
            0.25 + 0.2 * r.unit(),
            age - 0.2,
            5.0,
            WHITE,
        );
    }
}

/// The slap: flat palms throw a thin sheet of water out sideways, both ways along her shoulders; its rings
/// run out flattened, and fine drops fan sideways.
fn slap(c: &mut Crayon, s: &Splash, age: f64, big: f64, air: f64, her: Rgb) {
    let a = s.at;
    let side = across(s.up);
    if age < 0.22 {
        let u = age / 0.22;
        for sign in [-1.0, 1.0] {
            for k in 0..6 {
                let spread = (k as f64 - 2.5) * 0.13;
                let d = [
                    side[0] * sign + s.up[0] * spread,
                    side[1] * sign + s.up[1] * spread,
                ];
                let r0 = 8.0;
                let r1 = r0 + (22.0 + 6.0 * k as f64 % 3.0) * big * u * air.max(0.5);
                c.line(add(a, d, r0), add(a, d, r1), 2.6, WHITE, 1.0 - 0.5 * u);
            }
        }
        // the flat white of the palms' print
        c.fill(
            a,
            11.0 * big * (1.0 - u * 0.5),
            WHITE,
            0.8 * air.max(0.5),
            0.0,
        );
    }
    for k in 0..2 {
        let ra = age - k as f64 * 0.16;
        if ra <= 0.0 {
            continue;
        }
        let fade = (1.0 - ra / (s.life() * 0.6)).max(0.0).sqrt();
        let rx = 13.0 * big + ra * 40.0;
        let ry = 8.0 * big + ra * 22.0;
        let press = 0.9 * fade * s.vel.min(1.0);
        if k == 0 {
            // her colour over its own dark edge, so it holds on the turquoise
            ellipse(c, a, side, [rx, ry], 6.6, DEEP, 0.45 * press);
            ellipse(c, a, side, [rx, ry], 4.4, her, press);
        } else {
            ellipse(c, a, side, [rx, ry], 2.2, WHITE, press);
        }
    }
    let mut r = Rng::new((s.t0 * 1000.0) as u64 ^ 11);
    for _ in 0..12 {
        let sign = if r.unit() < 0.5 { -1.0 } else { 1.0 };
        let sp = r.signed() * 0.4;
        let d = [side[0] * sign + s.up[0] * sp, side[1] * sign + s.up[1] * sp];
        let far = (22.0 + 30.0 * r.unit()) * big * air.max(0.4);
        drop(c, a, d, far, 0.12 + 0.18 * r.unit(), age, 2.4, her);
    }
}

/// The cupped slap: a small hollow, a tight bright ring in her colour round a dark eye, and short spikes
/// all round it; its rings stay small and close together.
fn cup(c: &mut Crayon, s: &Splash, age: f64, big: f64, air: f64, her: Rgb) {
    let a = s.at;
    // she stands farthest from the middle: her marks drawn larger, so her part reads as the others' do
    let big = big * 2.1;
    if age < 0.2 {
        let k = 1.0 - age / 0.2;
        c.fill(a, 8.0 * big * air, DEEP, 0.95 * k, 0.7);
    }
    if age < 0.45 {
        let k = 1.0 - age / 0.45;
        c.ring(a, 11.0 * big, 8.0, DEEP, 0.4 * k.sqrt(), 0.02);
        c.ring(a, 11.0 * big, 5.4, her, 0.98 * k.sqrt(), 0.02);
        if age < 0.14 {
            let u = age / 0.14;
            let n = 12;
            for i in 0..n {
                let ang = i as f64 / n as f64 * TAU + s.t0;
                let d = [ang.cos(), ang.sin()];
                c.line(
                    add(a, d, 13.0 * big),
                    add(a, d, (13.0 + 12.0 * u * air) * big),
                    2.2,
                    WHITE,
                    1.0 - 0.4 * u,
                );
            }
        }
    }
    for k in 0..3 {
        let ra = age - 0.1 - k as f64 * 0.12;
        if ra <= 0.0 {
            continue;
        }
        let fade = (1.0 - ra / (s.life() - 0.3)).max(0.0).sqrt();
        let r = 14.0 * big + ra * 44.0;
        let col = if k == 2 { WHITE } else { her };
        c.ring(
            a,
            r,
            3.4 - 0.6 * k as f64,
            col,
            0.8 * fade * s.vel.min(1.0),
            0.2 + 0.4 * (1.0 - fade),
        );
    }
    // the little spout the cupped air throws up, falling back round her hands
    let mut r = Rng::new((s.t0 * 1000.0) as u64 ^ 23);
    for _ in 0..7 {
        let ang = r.unit() * TAU;
        let far = (14.0 + 16.0 * r.unit()) * big * air.max(0.4);
        drop(
            c,
            a,
            [ang.cos(), ang.sin()],
            far,
            0.18 + 0.12 * r.unit(),
            age - 0.05,
            3.0,
            her,
        );
    }
}

/// The scoop: a handful thrown in an arc toward the middle, the drops flying as dashes and landing far out
/// as a scatter of small rings in her colour; only a faint ring where the hands went in.
fn scoop(c: &mut Crayon, s: &Splash, age: f64, big: f64, air: f64, her: Rgb) {
    let a = s.at;
    if age < 0.12 {
        c.fill(a, 7.0 * big, WHITE, 0.7, 0.0);
    }
    rings(c, s, age, 10.0, 40.0, 1.6, WHITE, 1);
    let n = if s.big { 34 } else { 22 };
    let mut r = Rng::new((s.t0 * 1000.0) as u64 ^ s.seat as u64);
    let base = s.up[1].atan2(s.up[0]);
    for _ in 0..n {
        let ang = base + r.signed() * 0.75;
        let far = (40.0 + 90.0 * r.unit()) * big * air.max(0.5);
        let flight = 0.22 + 0.3 * r.unit();
        drop(c, a, [ang.cos(), ang.sin()], far, flight, age, 4.5, her);
    }
}

/// One drop: flown `far` along `d` in `flight` s (a dash along its path, bigger near the top of its arc),
/// then a small ring where it lands, in `col`.
#[allow(clippy::too_many_arguments)] // a drop is its path, its timing, its size and its colour
fn drop(
    c: &mut Crayon,
    a: [f64; 2],
    d: [f64; 2],
    far: f64,
    flight: f64,
    age: f64,
    w: f64,
    col: Rgb,
) {
    if age < 0.0 {
        return;
    }
    if age < flight {
        let u = age / flight;
        let p = add(a, d, far * u);
        let back = add(a, d, far * (u - 0.12).max(0.0));
        let lift = (u * (1.0 - u) * 4.0).max(0.0);
        c.line(back, p, w * (0.6 + 0.6 * lift), WHITE, 1.0);
    } else if age < flight + 0.7 {
        let ra = age - flight;
        let p = add(a, d, far);
        let (r, w, press) = (2.0 + ra * 16.0, (w * 0.6).max(1.6), 0.9 * (1.0 - ra / 0.7));
        if col != WHITE {
            // her colour over its own dark edge, so a scatter of drops holds on the turquoise
            c.ring(p, r, w + 2.0, DEEP, 0.4 * press, 0.25);
        }
        c.ring(p, r, w, col, press, 0.25);
    }
}

/// Rings running out from a stroke: `n` of them from radius `r0`, `speed` points a second, the first in
/// `col`, the rest white, fading.
#[allow(clippy::too_many_arguments)] // rings are their stroke, their start, speed, width, colour and count
fn rings(c: &mut Crayon, s: &Splash, age: f64, r0: f64, speed: f64, w: f64, col: Rgb, n: usize) {
    let n = n + usize::from(s.big);
    for k in 0..n {
        let ra = age - 0.08 - k as f64 * 0.2;
        if ra <= 0.0 {
            continue;
        }
        let r = r0 + ra * speed * (1.0 + 0.2 * k as f64);
        let fade = (1.0 - ra / (s.life() - 0.2)).max(0.0).sqrt();
        let colour = if k == 0 { col } else { WHITE };
        c.ring(
            s.at,
            r,
            w - k as f64 * 0.8,
            colour,
            0.9 * fade * s.vel.min(1.0),
            0.15 + 0.5 * (1.0 - fade),
        );
    }
}

/// What the cues and the tally show, taken from the band as a drawing is made (so the sheet can be drawn
/// later from it, exactly as it was).
#[derive(Default)]
pub struct Cues {
    pub pulse: f64,
    pub piece: bool,
    pub on: [bool; 4],
    pub beats: [Vec<Beat>; 4],
    pub held: u32,
}

impl Cues {
    pub fn take(&mut self, band: &Band) {
        self.held = band.game.held().0;
        self.on = band.joined;
        match band.piece() {
            Some(p) => {
                self.piece = true;
                self.pulse = p.clock.pulse;
                for (mine, theirs) in self.beats.iter_mut().zip(&p.beats) {
                    mine.clone_from(theirs);
                }
            }
            None => self.piece = false,
        }
    }
}

/// The flowers floating in to a played woman's hands, one ring of petals for each of her pulses, closing
/// on her hands as the pulse comes, a ring of her colour closing with them; struck, they burst out wide in
/// her colour with a bright ring; missed, they go dark and sink, drooping inward.
fn cues(c: &mut Crayon, pool: &Pool, cues: &Cues, t: f64) {
    if !cues.piece {
        return;
    }
    let lead = 2.0 * cues.pulse;
    for s in 0..4 {
        if !cues.on[s] {
            continue;
        }
        let spot = pool.spot(s);
        let her = HER[s];
        for b in &cues.beats[s] {
            let ahead = b.t - t;
            let turn = b.t * 1.3;
            match b.state {
                BeatState::Waiting if ahead > -0.2 && ahead < lead => {
                    let u = (ahead / lead).clamp(0.0, 1.0);
                    let r = 6.0 + 84.0 * u;
                    let press = 0.65 + 0.35 * (1.0 - u);
                    // five white flowers floating in on her hands, each a whole blossom over its own
                    // shadow (so they read as flowers, and over any ring of hers), larger as they near; a
                    // faint dashed ring joins them
                    c.ring(spot, r, 1.8, PETAL, 0.4 * press, 0.5);
                    for k in 0..5 {
                        let ang = turn + k as f64 / 5.0 * TAU + 0.6 * u;
                        let at = add(spot, [ang.cos(), ang.sin()], r);
                        flower(c, at, 7.0 + 4.0 * (1.0 - u), ang, PETAL, press);
                    }
                    if ahead < 0.12 * lead {
                        // now: the flowers are on her hands, her hands' place lit in her colour
                        c.ring(spot, 16.0, 4.0, her, 0.95, 0.0);
                    }
                }
                BeatState::Hit if -ahead < 0.45 => {
                    let k = (-ahead).max(0.0) / 0.45;
                    let r = 14.0 + 70.0 * k.sqrt();
                    for i in 0..5 {
                        let ang = turn + k + i as f64 / 5.0 * TAU;
                        let at = add(spot, [ang.cos(), ang.sin()], r);
                        flower(
                            c,
                            at,
                            10.0 * (1.0 + 0.4 * k),
                            ang + 2.0 * k,
                            her,
                            1.0 - k * 0.8,
                        );
                    }
                    c.ring(
                        spot,
                        12.0 + 40.0 * k,
                        5.0 * (1.0 - k) + 1.0,
                        WHITE,
                        1.0 - k,
                        0.05,
                    );
                }
                BeatState::Missed if -ahead < 0.9 => {
                    let k = (-ahead / 0.9).clamp(0.0, 1.0);
                    // just beyond her raised hands, where the stroke should have landed
                    let up = pool.woman(s).1;
                    missed(c, add(spot, up, 16.0), turn, k);
                }
                _ => {}
            }
        }
    }
}

/// A pulse let go: a dull splash that breaks apart where her hands should have struck (a flat blot of mud
/// cracking into lumps that drift away from each other, a ring broken into sagging grey pieces flung
/// outward and crumbling, the flowers gone dark, scattered and sinking), `k` from 0 to 1.
fn missed(c: &mut Crayon, spot: [f64; 2], turn: f64, k: f64) {
    let fade = 1.0 - k;
    let apart = k.sqrt();
    let mut r = Rng::new((turn * 1000.0) as u64 ^ 31);
    // the blot: whole at first, then cracking into five lumps that part
    for i in 0..5 {
        let a = i as f64 / 5.0 * TAU + turn;
        let at = add(spot, [a.cos(), a.sin()], 4.0 + 26.0 * apart);
        c.fill(at, (15.0 - 7.0 * k).max(3.0), MUD, 0.85 * fade, a);
    }
    c.fill(spot, 10.0 * fade, DEEP, 0.75 * fade, 0.0);
    for i in 0..7 {
        let a0 = i as f64 / 7.0 * TAU + turn + 0.3 * r.signed();
        let span = (0.4 + 0.3 * r.unit()) * (1.0 - 0.6 * k);
        let rad = 30.0 + 34.0 * apart + 9.0 * r.signed();
        // each piece tips as it flies, sags, and comes apart in two
        let tip = 0.8 * k * r.signed();
        let p = |a: f64, dr: f64| add(spot, [a.cos(), a.sin()], rad + dr);
        let gap = 0.12 * apart;
        c.line(
            p(a0 + tip, 0.0),
            p(a0 + span * 0.5 - gap, -5.0),
            6.0,
            DULL,
            0.95 * fade,
        );
        c.line(
            p(a0 + span * 0.5 + gap, -5.0 - 6.0 * k),
            p(a0 + span + tip, 2.0 - 8.0 * k),
            4.0,
            DULL,
            0.8 * fade,
        );
    }
    // the flowers, dark and scattered, shrinking as they sink
    for i in 0..5 {
        let a = turn + i as f64 / 5.0 * TAU + 0.5 * r.signed();
        let at = add(
            spot,
            [a.cos(), a.sin()],
            20.0 + 40.0 * apart * (0.6 + 0.6 * r.unit()),
        );
        flower(
            c,
            at,
            8.0 * (1.0 - 0.6 * k),
            a + 3.0 * k,
            MUD,
            0.95 * (1.0 - k * 0.7),
        );
    }
}

/// One floating blossom (five round petals and a yellow heart, over a dark shadow), `size` across its
/// petals, at `turn`, in `col`.
fn flower(c: &mut Crayon, at: [f64; 2], size: f64, turn: f64, col: Rgb, press: f64) {
    if press <= 0.01 || size <= 0.5 {
        return;
    }
    let pet = size * 0.42;
    for (col, grow, p) in [(DEEP, 1.25, 0.5 * press), (col, 1.0, press)] {
        for k in 0..5 {
            let a = turn + k as f64 / 5.0 * TAU;
            c.fill(
                add(at, [a.cos(), a.sin()], size * 0.5),
                pet * grow,
                col,
                p,
                a,
            );
        }
    }
    c.fill(at, size * 0.24, HEART, press, turn);
}

/// A dull grey: the water gone flat.
const DULL: Rgb = [0.56, 0.53, 0.48];

/// A dull brown-grey: a flower gone under.
pub const MUD: Rgb = [0.3, 0.24, 0.2];

/// The pieces held in a row: a red hibiscus for each, floating in the middle.
fn held(c: &mut Crayon, size: [f64; 2], n: u32, t: f64) {
    let mid = [size[0] * 0.5, size[1] * 0.5];
    for i in 0..n.min(6) {
        let ang = i as f64 / n.max(1) as f64 * TAU + t * 0.1;
        let off = if n == 1 { 0.0 } else { 22.0 };
        let at = [mid[0] + off * ang.cos(), mid[1] + off * ang.sin()];
        for k in 0..5 {
            let a = k as f64 / 5.0 * TAU + i as f64;
            let d = [a.cos(), a.sin()];
            c.fill([at[0] + d[0] * 6.0, at[1] + d[1] * 6.0], 5.5, RED, 0.95, a);
        }
        c.line(at, at, 3.5, HEART, 1.0);
    }
}

/// A hand's wake: two lines spreading behind it.
fn wake(c: &mut Crayon, pool: &Pool, t: f64) {
    for w in pool.wake.windows(2) {
        let (a, b) = (w[0], w[1]);
        if (b.t - a.t).abs() > 0.2 {
            continue;
        }
        let age = t - b.t;
        let fade = (1.0 - age / 1.6).max(0.0);
        let d = [b.at[0] - a.at[0], b.at[1] - a.at[1]];
        let len = d[0].hypot(d[1]).max(1e-6);
        let n = [-d[1] / len, d[0] / len];
        let spread = 4.0 + age * 22.0;
        for side in [-1.0, 1.0] {
            let o = [n[0] * spread * side, n[1] * spread * side];
            c.line(
                [a.at[0] + o[0], a.at[1] + o[1]],
                [b.at[0] + o[0], b.at[1] + o[1]],
                1.8,
                WHITE,
                0.8 * fade,
            );
        }
    }
}

/// The whole water sheet for the drawing at `t`.
pub fn draw(c: &mut Crayon, pool: &Pool, cues: &Cues, t: f64, shadows: &[([f64; 2], f64)]) {
    let size = pool.size;
    shallows(c, size);
    caustics(c, size, t);
    // the women's bodies below the water: a dark shape round each, and the ring the water makes at her waist
    for s in 0..4 {
        let (at, _) = pool.woman(s);
        c.fill(at, 26.0, DEEP, 0.5, 0.2 + s as f64);
        // her ring at the waist, in her colour: bold and whole when a finger plays her
        let yours = cues.piece && cues.on[s];
        c.ring(
            at,
            44.0 + 2.0 * (t * 2.0 + s as f64).sin(),
            if yours { 3.0 } else { 1.6 },
            HER[s],
            if yours { 0.95 } else { 0.45 },
            if yours { 0.04 } else { 0.5 },
        );
    }
    // the hands' shadows on the water (the sun high and a little behind the bottom woman's left)
    for &(p, z) in shadows {
        if z > -0.1 {
            let off = 4.0 + 12.0 * z.max(0.0);
            c.fill([p[0] + off * 0.6, p[1] + off * 0.8], 4.5, DEEP, 0.55, 0.0);
        }
    }
    wake(c, pool, t);
    for s in &pool.splashes {
        splash(c, s, t);
    }
    self::cues(c, pool, cues, t);
    held(c, size, cues.held, t);
}
