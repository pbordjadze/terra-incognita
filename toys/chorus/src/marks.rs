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
    /// seconds since its phrase began
    pub age: f64,
    /// how far its place is into its dawn chorus (0..1), and how lit the ground there is (0 night .. 1 day)
    pub awake: f32,
    pub lit: f32,
}

/// The most wild singers drawn at once: past this the band is thinned evenly, so it stays a band of song over
/// land that still reads as land, never glitter over all of it.
pub const WILD_DRAWN: usize = 48;

/// A song shown as the process would catch it: rings of sound running out from the singer, fast enough that
/// between the red exposure and the green one a ring has grown by a few pixels, so each stands doubled, red
/// outside and blue-green in, or the other way (Kinemacolor's fringe, where it belongs: on what moves).
fn ripples(p: &mut Painter, c: [f32; 2], age: f64, seed: u32, size: f32, a: f32, px: f32) {
    // a ring every third of a second, each out to its size in half a second
    if age < 0.0 {
        return;
    }
    let off = (seed & 0xFF) as f64 / 255.0 * 0.33;
    for k in 0..2 {
        let u = (((age + off) / 0.33).fract() + k as f64) * 0.66;
        if u >= 1.0 || u < 0.0 {
            continue;
        }
        let u = u as f32;
        let r = (1.5 + size * u) * px;
        let fade = (1.0 - u) * (1.0 - u) * (age as f32 / 0.12).min(1.0);
        p.ring(c, r, 0.45 * px, 0.5 * px, [1.0, 0.9, 0.72, a * fade]);
    }
}

/// The wild birds singing on the side facing the eye: a faint warm haze where each sings (where many do, the
/// band of song glows) and its song's rings; at most [`WILD_DRAWN`].
pub fn wild(p: &mut Painter, w: &Wild, view: &View, t: f64, px: f32) {
    let singing = w
        .sites
        .iter()
        .filter(|s| s.voice.singing(t) && sky::dot(s.p, view.f) > 0.05)
        .count();
    let keep = (WILD_DRAWN as f32 / singing.max(1) as f32).min(1.0);
    for s in &w.sites {
        if !s.voice.singing(t) {
            continue;
        }
        let (q, facing) = view.project(s.p);
        if facing <= 0.05 {
            continue;
        }
        let h = (s.voice.seed.wrapping_mul(0x9E37_79B9) >> 8) as f32 / (1u32 << 24) as f32;
        let edge = (facing as f32 / 0.3).min(1.0);
        let c = [q[0] as f32 * px, q[1] as f32 * px];
        p.glow(c, c, 9.0 * px, 7.0 * px, [1.0, 0.72, 0.42, 0.007 * edge]);
        if h > keep {
            continue;
        }
        let g = s.voice.glint(t);
        // (foreshortened toward the limb, as a ring on the ground would be)
        ripples(
            p,
            c,
            t - s.voice.t0,
            s.voice.seed,
            5.0 + 4.0 * facing as f32,
            0.4 * edge,
            px,
        );
        p.glow(c, c, 0.6 * px, 0.8 * px, [1.0, 0.95, 0.82, 0.5 * g * edge]);
    }
}

/// Someone else's bird: a small perched mark, each its own size and facing, lit as the ground under it is lit
/// (in the night only a faint shape); as its dawn comes a soft light blooms under it, and while it sings its
/// rings run out, smaller than mine. Mine alone has its colours and the ring.
pub fn other(p: &mut Painter, f: &Figure, view: &View, px: f32) {
    let (q, facing) = view.project(f.at);
    if facing <= 0.0 || f.alpha <= 0.0 {
        return;
    }
    let size = 0.85 + 0.3 * ((f.seed >> 3) & 0x1F) as f32 / 31.0;
    let dir = if f.seed & 1 == 0 { 1.0 } else { -1.0 };
    let s = px * 0.55 * size * (0.6 + 0.4 * facing.min(1.0) as f32);
    let lift = f.lift as f32 * 22.0 * s;
    let c = [q[0] as f32 * px, q[1] as f32 * px - lift];
    let light = f.lit.max(f.awake);
    let a = f.alpha * (0.25 + 0.75 * light);
    let o = |dx: f32, dy: f32| [c[0] + dir * dx * s, c[1] + dy * s];
    if f.awake > 0.0 {
        let k = 0.06 * f.awake * f.alpha;
        p.glow(c, c, 9.0 * s, 9.0 * s, [1.0, 0.8, 0.55, k]);
    }
    if f.singing > 0.0 {
        ripples(p, c, f.age, f.seed, 8.0, 0.45 * f.alpha, px);
    }
    let ink = [0.03, 0.025, 0.02, 0.9 * a];
    let v = 0.3 + 0.7 * light;
    let body = [0.66 * v, 0.58 * v, 0.47 * v, a];
    let h = 1.6 * f.singing;
    // tail, body, head, beak: a perched bird's outline, then its fill
    p.line(o(-4.0, 0.8), o(-10.0, 3.8), 1.6 * s, 0.5 * s, ink);
    p.line(o(-4.0, 0.8), o(2.6, -0.8), 4.2 * s, 0.6 * s, ink);
    p.disc(o(5.2, -4.0 - h), 3.2 * s, 0.6 * s, ink);
    p.line(o(-4.0, 0.8), o(-9.4, 3.4), 0.8 * s, 0.4 * s, body);
    p.line(o(-4.0, 0.8), o(2.6, -0.8), 3.0 * s, 0.5 * s, body);
    p.disc(o(5.2, -4.0 - h), 2.1 * s, 0.5 * s, body);
    p.line(
        o(7.6, -4.4 - h),
        o(10.4, -4.6 - h * 1.3),
        0.7 * s,
        0.4 * s,
        ink,
    );
}

/// Where a finger is down or just was: a ring at once under it, so a touch shows before anything has flown.
pub fn touch(p: &mut Painter, at: [f64; 2], age: f64, held: bool, px: f32) {
    let c = [at[0] as f32 * px, at[1] as f32 * px];
    let u = (age / 0.45).clamp(0.0, 1.0) as f32;
    let (r, a) = if held {
        (10.0 + 6.0 * u, 0.75)
    } else {
        (10.0 + 20.0 * u, 0.75 * (1.0 - u))
    };
    if a > 0.0 {
        p.ring(c, r * px, 1.0 * px, 0.7 * px, [1.0, 0.92, 0.76, a]);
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
    if f.mine && f.singing > 0.0 {
        ripples(p, c, f.age, f.seed, 20.0, 0.6 * a, px);
    }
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
        age: t - b.voice.t0,
        awake: 0.0,
        lit: 1.0,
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
