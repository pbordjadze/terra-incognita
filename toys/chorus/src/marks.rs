//! What is painted over each exposure of the Earth, in record pixels: the wild birds' song as a glint of light
//! where each sings (a faint warm haze for each, so where many sing the band of song glows), and the people's
//! birds as small perched figures, mine ringed. All drawn as they are at the instant of the exposure.

use crate::birds::{Bird, Voice, Wild};
use crate::sky::{self, View};
use crate::songs::Song;
use toy_kit::paint::{pm, Painter};

/// A person's bird to draw: where, how it is (singing, flying), how shown (fading in or out), whether mine.
pub struct Figure {
    pub at: [f64; 3],
    pub lift: f64,
    pub singing: f32,
    pub alpha: f32,
    pub mine: bool,
    /// its breast's colour (the robin's orange, the others' paler)
    pub breast: [f32; 3],
    pub t: f64,
    pub seed: u32,
}

/// The glints of the wild birds singing on the side facing the eye.
pub fn wild(p: &mut Painter, w: &Wild, view: &View, t: f64, px: f32) {
    for s in &w.sites {
        if !s.voice.singing(t) {
            continue;
        }
        let (q, facing) = view.project(s.p);
        if facing <= 0.05 {
            continue;
        }
        let c = [q[0] as f32 * px, q[1] as f32 * px];
        let edge = (facing as f32 / 0.3).min(1.0);
        p.glow(
            c,
            c,
            10.0 * px,
            7.0 * px,
            pm([1.0, 0.72, 0.42, 0.045 * edge]),
        );
        // a site stands for several birds: each its own spark, a few points apart
        for who in 0..3u32 {
            let a = s.voice.glint_of(t, who) * edge;
            if a <= 0.0 {
                continue;
            }
            let h = s.voice.seed.wrapping_add(who.wrapping_mul(0x9E37_79B9));
            let dx = ((h & 0xFF) as f32 / 255.0 - 0.5) * 9.0 * facing as f32;
            let dy = (((h >> 8) & 0xFF) as f32 / 255.0 - 0.5) * 9.0;
            let k = [c[0] + dx * px, c[1] + dy * px];
            p.glow(k, k, 0.9 * px, 1.2 * px, pm([1.0, 0.95, 0.82, 0.8 * a]));
        }
    }
}

/// A perched songbird about sixteen points long, facing right on a twig: tail, body, wing, a coloured breast,
/// head, eye and beak (open while it sings, the head raised), and in flight two beating wings; mine in a ring.
pub fn figure(p: &mut Painter, f: &Figure, view: &View, px: f32) {
    let (q, facing) = view.project(f.at);
    if facing <= 0.0 || f.alpha <= 0.0 {
        return;
    }
    let s = px * if f.mine { 1.0 } else { 0.72 } * (0.6 + 0.4 * facing.min(1.0) as f32);
    let lift = f.lift as f32 * 30.0 * s;
    let c = [q[0] as f32 * px, q[1] as f32 * px - lift];
    let o = |dx: f32, dy: f32| [c[0] + dx * s, c[1] + dy * s];
    let a = f.alpha;
    let ink = pm([0.03, 0.025, 0.02, 0.85 * a]);
    let back = pm([0.46, 0.37, 0.28, a]);
    let wing = pm([0.3, 0.23, 0.17, a]);
    let breast = pm([f.breast[0], f.breast[1], f.breast[2], a]);
    if f.mine {
        let pulse = 1.0 + 0.2 * f.singing;
        p.ring(
            o(-1.0, 0.5),
            15.0 * s * pulse,
            1.2 * s,
            0.8 * s,
            pm([1.0, 0.9, 0.7, 0.6 * a]),
        );
    }
    // its shadow on the ground under it while it flies
    if f.lift > 0.0 {
        let g = [q[0] as f32 * px, q[1] as f32 * px];
        p.disc(
            g,
            4.0 * s,
            2.5 * s,
            pm([0.0, 0.0, 0.0, 0.35 * a * f.lift as f32]),
        );
    } else {
        p.line(o(-5.0, 6.2), o(7.0, 6.0), 0.8 * s, 0.5 * s, ink);
        p.line(o(-0.5, 3.0), o(-0.8, 6.0), 0.45 * s, 0.4 * s, ink);
        p.line(o(1.5, 3.0), o(1.7, 6.0), 0.45 * s, 0.4 * s, ink);
    }
    let h = [0.6 * f.singing, -1.6 * f.singing];
    let hd = |dx: f32, dy: f32| o(dx + h[0], dy + h[1]);
    // the dark edge round it, so it reads on snow and on night alike
    p.line(o(-5.0, 1.0), o(-11.0, 4.6), 1.9 * s, 0.7 * s, ink);
    p.line(o(-5.0, 1.0), o(2.8, -0.8), 4.3 * s, 0.7 * s, ink);
    p.disc(hd(5.0, -4.0), 3.5 * s, 0.7 * s, ink);
    p.line(o(-5.0, 1.0), o(-11.0, 4.6), 1.0 * s, 0.5 * s, back);
    p.line(o(-5.0, 1.0), o(2.8, -0.8), 3.4 * s, 0.5 * s, back);
    p.disc(hd(5.0, -4.0), 2.7 * s, 0.5 * s, back);
    p.disc(o(3.0, 0.4), 2.6 * s, 0.6 * s, breast);
    p.disc(hd(5.6, -3.2), 1.7 * s, 0.5 * s, breast);
    p.line(o(-4.0, -0.6), o(1.4, -1.4), 1.5 * s, 0.5 * s, wing);
    p.disc(hd(6.0, -4.7), 0.65 * s, 0.3 * s, ink);
    let gape = 1.1 * f.singing;
    p.line(
        hd(7.4, -4.4),
        hd(10.2, -4.4 - gape),
        0.55 * s,
        0.35 * s,
        ink,
    );
    p.line(
        hd(7.4, -3.8),
        hd(10.0, -3.6 + gape),
        0.55 * s,
        0.35 * s,
        ink,
    );
    if f.lift > 0.0 {
        let beat = (f.t * 15.0 + f.seed as f64).sin() as f32;
        for side in [-1.0f32, 1.0] {
            let w = o(-2.0 + side * 2.0, -8.0 * beat - 1.0);
            p.line(o(-1.0, -0.8), w, 1.6 * s, 0.5 * s, ink);
            p.line(o(-1.0, -0.8), w, 0.9 * s, 0.4 * s, wing);
        }
    }
}

/// A person's bird as drawn now.
pub fn of(b: &Bird, t: f64, alpha: f32, mine: bool) -> Figure {
    let (at, lift) = b.at(t);
    Figure {
        at,
        lift,
        singing: sing_pose(&b.voice, t),
        alpha,
        mine,
        breast: breast(b.song),
        t,
        seed: b.voice.seed & 0xFF,
    }
}

/// A kind's breast: the robins' orange, the cardinal's red, the others' buff and cream.
fn breast(song: Song) -> [f32; 3] {
    match song {
        Song::Robin | Song::AmRobin | Song::RobinChat => [0.95, 0.5, 0.22],
        Song::Cardinal => [0.85, 0.2, 0.14],
        Song::Blackbird | Song::MagpieRobin | Song::Magpie | Song::Koel => [0.18, 0.16, 0.15],
        Song::Kookaburra | Song::Dove => [0.9, 0.84, 0.74],
        _ => [0.86, 0.74, 0.56],
    }
}

/// How far a singer's head is up (0..1): up while it sings, note by note.
fn sing_pose(v: &Voice, t: f64) -> f32 {
    if !v.singing(t) {
        return 0.0;
    }
    (0.55 + 0.45 * v.glint(t)).min(1.0)
}

/// Whether a screen point (points) is on my bird.
pub fn on(b: &Bird, view: &View, at: [f64; 2], t: f64) -> bool {
    let (p, _) = b.at(t);
    let (q, facing) = view.project(p);
    facing > 0.0 && (q[0] - at[0]).hypot(q[1] - at[1]) < 24.0
}

/// A place's point on the unit sphere (for a peer's bird kept as lon, lat).
pub fn place(lon: f64, lat: f64) -> [f64; 3] {
    sky::unit(lon, lat)
}
