//! What is painted over each exposure of the Earth, in record pixels: the wild birds as small dark birds in the
//! first light while they sing, the others' birds pale and blooming with light as they sing, and mine in its
//! colours and its ring. All drawn as they are at the instant of the exposure.

use crate::birds::{Bird, Voice, Wild};
use crate::figures;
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
    pub song: Song,
}

/// The most wild singers drawn at once: past this the band is thinned evenly, so it stays a band of song over
/// land that still reads as land, never glitter over all of it.
pub const WILD_DRAWN: usize = 16;

/// A song shown as the process would catch it: rings of sound running out from the singer, fast enough that
/// between the red exposure and the green one a ring has grown by a few pixels, so each stands doubled, red
/// outside and blue-green in, or the other way (Kinemacolor's fringe, where it belongs: on what moves). Mine only.
fn ripples(p: &mut Painter, c: [f32; 2], age: f64, seed: u32, size: f32, a: f32, px: f32) {
    // a ring every third of a second, each out to its size in half a second
    if age < 0.0 {
        return;
    }
    let off = (seed & 0xFF) as f64 / 255.0 * 0.33;
    for k in 0..2 {
        let u = (((age + off) / 0.33).fract() + k as f64) * 0.66;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let u = u as f32;
        let r = (1.5 + size * u) * px;
        let fade = (1.0 - u) * (1.0 - u) * (age as f32 / 0.12).min(1.0);
        p.ring(c, r, 0.45 * px, 0.5 * px, [1.0, 0.9, 0.72, a * fade]);
    }
}

/// How a wild singer shows now (0..1): in as it starts, out a little after it stops.
fn presence(v: &Voice, t: f64) -> f32 {
    let into = t - v.t0;
    let left = v.t0 + v.len - t;
    if into.is_nan() || into < 0.0 || left < -0.5 {
        return 0.0;
    }
    ((into / 0.15).min(1.0 + left / 0.5)).clamp(0.0, 1.0) as f32
}

/// The wild birds singing on the side facing the eye: each a small dark bird against the first light where it
/// sits (a soft warm patch of the dawn behind it), its song leaving its bill; at most [`WILD_DRAWN`], thinned
/// evenly past that.
pub fn wild(p: &mut Painter, w: &Wild, view: &View, sun: [f64; 3], t: f64, px: f32) {
    let shown =
        |s: &&crate::birds::Site| presence(&s.voice, t) > 0.0 && sky::dot(s.p, view.f) > 0.08;
    let singing = w.sites.iter().filter(shown).count();
    let keep = (WILD_DRAWN as f32 / singing.max(1) as f32).min(1.0);
    for s in w.sites.iter().filter(shown) {
        let h = (s.voice.seed.wrapping_mul(0x9E37_79B9) >> 8) as f32 / (1u32 << 24) as f32;
        let (q, facing) = view.project(s.p);
        let c = [q[0] as f32 * px, q[1] as f32 * px];
        let edge = ((facing as f32 - 0.08) / 0.25).clamp(0.0, 1.0);
        let on = presence(&s.voice, t) * edge;
        // where many sing, the band of song is a little warmer
        p.glow(c, c, 8.0 * px, 7.0 * px, [1.0, 0.72, 0.42, 0.006 * on]);
        if h > keep {
            continue;
        }
        let (size, lean, dir) = figures::individual(s.voice.seed ^ s.pitch.to_bits());
        let b = figures::of_kind(s.song);
        let g = s.voice.glint(t);
        let pose = figures::Pose {
            c,
            s: px * 0.58 * size * (0.55 + 0.45 * facing as f32),
            dir,
            lean,
            head_up: if s.voice.singing(t) {
                0.5 + 0.5 * g
            } else {
                figures::rest_head(s.voice.seed)
            },
            gape: g,
        };
        // before the sun is up, the dawn's light behind it, so it stands dark in the light
        let dim = (1.0 - (sky::altitude(s.p, sun) as f32 + 2.0) / 6.0).clamp(0.0, 1.0);
        p.disc(c, 3.5 * px, 4.0 * px, [1.0, 0.8, 0.56, 0.12 * on * dim]);
        figures::silhouette(p, &b, &pose, [0.025, 0.02, 0.018, 0.92 * on], None);
        if s.voice.singing(t) {
            let (tip, d) = figures::bill_tip(&b, &pose);
            figures::song_arcs(
                p,
                tip,
                d,
                t - s.voice.t0,
                7.0 * px,
                0.28 * px,
                [1.0, 0.9, 0.72, 0.35 * on],
            );
        }
    }
}

/// How a person's bird blooms as it sings: up in a quarter second as a phrase starts, dying away over
/// a couple of seconds.
pub fn bloom(age: f64) -> f32 {
    if age.is_nan() || !(0.0..=8.0).contains(&age) {
        return 0.0;
    }
    if age < 0.25 {
        (age / 0.25) as f32
    } else {
        (-(age - 0.25) / 1.8).exp() as f32
    }
}

/// Someone else's bird: a dark bird lit from behind, a warm rim of light round its whole shape (so it reads as
/// a bird, never a patch of light), dim while it waits for its dawn or sits in the day; as its dawn comes (or
/// its person asks it) it sings and the rim brightens and fades again. Its own build by its kind, its own size,
/// lean, facing and set of its head. Mine alone has colours and a ring.
pub fn other(p: &mut Painter, f: &Figure, view: &View, px: f32) {
    let (q, facing) = view.project(f.at);
    if facing <= 0.0 || f.alpha <= 0.0 {
        return;
    }
    let seed = f.seed.wrapping_mul(0x2545_F491) ^ 0x5bd1;
    let (size, lean, dir) = figures::individual(seed);
    let b = figures::of_kind(f.song);
    let s = px * 0.76 * size * (0.55 + 0.45 * facing.min(1.0) as f32);
    let lift = f.lift as f32 * 22.0 * s;
    let c = [q[0] as f32 * px, q[1] as f32 * px - lift];
    let bl = bloom(f.age) * f.alpha;
    let edge = (facing as f32 / 0.2).min(1.0);
    let rest = 0.3 + 0.2 * f.lit.max(f.awake);
    let a = f.alpha * edge;
    if bl > 0.0 {
        // the light it stands in: soft and small, under the rim, never over the bird
        p.glow(c, c, 3.0 * s, 9.0 * s, [1.0, 0.74, 0.46, 0.05 * bl * edge]);
    }
    let pose = figures::Pose {
        c,
        s,
        dir,
        lean,
        head_up: f.singing.max(figures::rest_head(seed)),
        gape: f.singing,
    };
    let rim = rest + (1.0 - rest) * bl;
    figures::silhouette(
        p,
        &b,
        &pose,
        [0.11, 0.075, 0.05, 0.92 * a],
        Some(([0.86 * rim, 0.62 * rim, 0.36 * rim, a], 0.38)),
    );
    if f.singing > 0.0 {
        let (tip, d) = figures::bill_tip(&b, &pose);
        figures::song_arcs(
            p,
            tip,
            d,
            f.age,
            8.0 * px,
            0.45 * px,
            [1.0, 0.86, 0.64, 0.55 * a],
        );
    }
}

/// Where a finger is down or just was: a ring at once under it, so a touch shows before anything has flown.
pub fn touch(p: &mut Painter, at: [f64; 2], age: f64, held: bool, px: f32) {
    let c = [at[0] as f32 * px, at[1] as f32 * px];
    // (out to its size in half a second, still seen as it widens for most of a second)
    let u = (age / 0.5).clamp(0.0, 1.0) as f32;
    let fade = (1.0 - age as f32 / 0.9).clamp(0.0, 1.0);
    let (r, a) = if held {
        (10.0 + 6.0 * u, 0.75)
    } else {
        (10.0 + 20.0 * u, 0.75 * fade.sqrt())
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
        seed: b.id,
        age: t - b.voice.t0,
        awake: 0.0,
        lit: 1.0,
        song: b.song,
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
