//! The guests along the flume, on cels as `cels.rs`: round, warm people as Masaoka drew his (a big head
//! with a cherub's face, each figure traced in one thin line round all its parts and painted flat in soft
//! tones on the back, its shadow tone washed inside the line), each showing the game: the guest who asks
//! holds a bowl up and leans in, a mouthful is slurped, a bundle that fed its asker is bowed for and its
//! bowl carried to the player's tray, and the asker's noodles in another's chopsticks are a loss, plain
//! on the asker's face the moment they are taken. Their faces are `faces.rs`, the trays `trays.rs`.

use crate::cels::{trough, Brush, Moment, INK_C, NOODLE};
use crate::faces;
use crate::flume::{bowls, Flume, Phase, Where, AT, BOWL, BUNDLES, GUESTS, LIFT, SLIP};
use crate::look::View;
use crate::trays::{bowl_shape, FLY_FROM};

pub const SKIN: [f32; 4] = [0.98, 0.88, 0.78, 1.0];
const CHOPSTICK: [f32; 4] = [0.82, 0.68, 0.44, 1.0];
pub const WHITE: [f32; 4] = [0.98, 0.98, 0.96, 1.0];

/// How long the asker bows for a bundle that fed them (s).
pub const BOW: f64 = 1.2;
/// How long a loss shows on the asker's face (s).
const DISMAY: f64 = 1.6;

/// Each guest: their size, the garment's paint, its sash, and how their hair is done.
pub struct Kind {
    size: f64,
    cloth: [f32; 4],
    sash: [f32; 4],
    pub look: Look,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    Bob,
    Bun,
    Hat,
    Ribbon,
}

pub const KINDS: [Kind; GUESTS] = [
    Kind {
        size: 0.86,
        cloth: [0.86, 0.42, 0.34, 1.0],
        sash: [0.96, 0.86, 0.40, 1.0],
        look: Look::Bob,
    },
    Kind {
        size: 1.0,
        cloth: [0.50, 0.56, 0.70, 1.0],
        sash: [0.30, 0.24, 0.30, 1.0],
        look: Look::Bun,
    },
    Kind {
        size: 1.06,
        cloth: [0.30, 0.38, 0.56, 1.0],
        sash: [0.86, 0.80, 0.64, 1.0],
        look: Look::Hat,
    },
    Kind {
        size: 0.94,
        cloth: [0.94, 0.86, 0.80, 1.0],
        sash: [0.80, 0.30, 0.36, 1.0],
        look: Look::Ribbon,
    },
];

pub fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn ease(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// What a guest is doing now, as their face and body show it.
#[derive(Clone, Copy, PartialEq)]
pub enum Mood {
    Waiting,
    /// Holding a bowl up for the bundle coming.
    Asking,
    /// Slurping a mouthful.
    Eating,
    /// Bowing for a bundle that fed them (0 .. 1 through the bow).
    Bowing(f64),
    /// Their noodles gone past or into someone else.
    Dismayed,
}

fn up_of(f: &Flume, g: usize) -> f64 {
    let mut up: f64 = 0.0;
    for s in f.strands.iter().flatten() {
        if let Where::Caught(gg, at) = s.at {
            if gg == g {
                up = up.max((f.t - at) / LIFT);
            }
        }
    }
    up
}

fn playing(f: &Flume) -> bool {
    matches!(f.phase, Phase::Playing(_))
}

fn mood(f: &Flume, g: usize) -> Mood {
    // a round's end, once its tray is counted: all bow for a good one, all droop over a poor one
    if let Phase::Shown(at) = f.phase {
        let counted = crate::REVEAL_FROM + crate::REVEAL_EVERY * BUNDLES as f64;
        let age = f.t - at - counted;
        if let (true, Some(m)) = (age > 0.0, f.player.and_then(|p| f.marks[p])) {
            let n = bowls(&m.fills);
            if n <= 1 {
                return Mood::Dismayed;
            }
            if n >= 4 {
                return Mood::Bowing((age / BOW).min(1.0));
            }
        }
    }
    let since = f.t - f.settled_at;
    let round = playing(f) || matches!(f.phase, Phase::Shown(_));
    if round && f.last_asker == g && (0.0..BOW).contains(&since) {
        return if f.last_fill >= BOWL {
            Mood::Bowing(since / BOW)
        } else {
            Mood::Dismayed
        };
    }
    let asking = f.asker == g && f.lead().is_some();
    if asking && playing(f) && (0.0..DISMAY).contains(&(f.t - f.stolen_at)) {
        return Mood::Dismayed;
    }
    if up_of(f, g) > 0.5 {
        return Mood::Eating;
    }
    if asking {
        return Mood::Asking;
    }
    Mood::Waiting
}

/// A guest's body as drawn now: shoulders, head, the unit, the mood, and how long since their bundle was
/// taken from them (s; large if it wasn't).
pub struct Pose {
    pub u: f64,
    pub sh: [f64; 2],
    pub head: [f64; 2],
    pub mood: Mood,
    pub robbed: f64,
}

fn pose(v: &View, f: &Flume, g: usize, m: Moment) -> Pose {
    let k = &KINDS[g];
    let u = v.stage().1 * 0.015 * k.size;
    let hips = v.seat(g);
    let mood = mood(f, g);
    let (lift, fwd, down) = match mood {
        // up on their knees, bobbing with eagerness
        Mood::Asking => (
            1.6 * u + ((m.drawing as f64) * 0.9).sin().abs() * u * 0.8,
            0.0,
            0.0,
        ),
        Mood::Bowing(k) => {
            let b = (k * std::f64::consts::PI).sin();
            (0.0, 1.6 * u * b, 3.0 * u * b)
        }
        // slumped: the shoulders down, the head hung forward
        Mood::Dismayed => (-1.2 * u, 0.9 * u, 2.4 * u),
        _ => (0.0, 0.0, 0.0),
    };
    let sh = [hips[0] + fwd * 0.5, hips[1] - 7.0 * u - lift + down * 0.4];
    let head = [sh[0] + fwd, sh[1] - 4.8 * u + down];
    let robbed = if f.asker == g && playing(f) {
        f.t - f.stolen_at
    } else {
        9.0
    };
    Pose {
        u,
        sh,
        head,
        mood,
        robbed,
    }
}

/// The guests' bodies and heads, behind the flume: each kimono one shape under one line, wide at the lap
/// where they kneel, its shadow tone on the side away from the light, the collar crossed and the sash.
pub fn bodies(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    for g in 0..GUESTS {
        let k = &KINDS[g];
        let p = pose(v, f, g, m);
        let u = p.u;
        let hips = v.seat(g);
        let lap = [hips[0], hips[1] - 0.8 * u];
        let chest = [p.sh[0], p.sh[1] + 1.4 * u];
        b.figure(|b| {
            b.part(chest, lap, 2.9 * u, 4.9 * u, k.cloth);
            b.part(
                [p.sh[0] - 2.0 * u, p.sh[1] + 1.0 * u],
                [p.sh[0] + 2.0 * u, p.sh[1] + 1.0 * u],
                1.4 * u,
                1.4 * u,
                k.cloth,
            );
            b.tone(chest, lap, 4.2 * u, k.cloth);
        });
        // the folds the cloth falls in, a stroke of the shadow tone
        let fold = crate::cels::shade(k.cloth);
        for (x0, x1) in [(-1.8, -2.8), (1.2, 2.6)] {
            b.wash(
                [chest[0] + x0 * u, chest[1] + 2.6 * u],
                [lap[0] + x1 * u, lap[1] + 2.4 * u],
                0.16 * u,
                0.2 * u,
                fold,
            );
        }
        // the sash across the waist, the collar's crossing (left over right) at the throat
        let waist = lerp(chest, lap, 0.45);
        let wide = 3.6 * u;
        b.part(
            [waist[0] - wide, waist[1] + 0.2 * u],
            [waist[0] + wide, waist[1] - 0.1 * u],
            0.75 * u,
            0.75 * u,
            k.sash,
        );
        b.line(
            [p.sh[0] - 1.4 * u, p.sh[1] + 0.2 * u],
            [p.sh[0] + 0.5 * u, waist[1] - 0.8 * u],
            0.38 * u,
            WHITE,
        );
        b.line(
            [p.sh[0] + 1.4 * u, p.sh[1] + 0.2 * u],
            [p.sh[0] - 0.1 * u, p.sh[1] + 2.4 * u],
            0.34 * u,
            WHITE,
        );
        faces::head(b, &p, k.look, m);
    }
}

/// The guests' arms: the chopsticks reaching into the flume (snapping, lifting what they catch) and the
/// bowl in the other hand, raised high by the guest who is asking.
pub fn arms(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    let (side, n) = View::along(f.shown());
    let w = trough(v);
    for g in 0..GUESTS {
        let k = &KINDS[g];
        let p = pose(v, f, g, m);
        let u = p.u;
        let mouth = [p.head[0] + 1.6 * u, p.head[1] + 2.2 * u];
        let dip = v.at(AT[g], f.shown());
        let dip = [dip[0] + n[0] * w * 0.05, dip[1] + n[1] * w * 0.05];
        // how far up a caught mouthful is (0 in the water .. 1 at the mouth)
        let up = up_of(f, g);
        let tip = lerp(dip, [mouth[0] + 1.0 * u, mouth[1] + 1.4 * u], ease(up));
        let hand = [tip[0] - 1.6 * u, tip[1] - 6.0 * u];
        let shoulder = [p.sh[0] + 2.4 * u, p.sh[1] + 0.9 * u];
        let elbow = [
            (shoulder[0] + hand[0]) * 0.5 + 2.4 * u,
            (shoulder[1] + hand[1]) * 0.5 + 1.5 * u,
        ];
        arm(b, shoulder, elbow, hand, u, k.cloth);
        // the chopsticks: open while waiting, shut just after a snap
        let gu = &f.guests[g];
        let since = f.t - gu.last_snap;
        let open = if since < 0.14 { 0.15 } else { 0.9 };
        for e in [-1.0, 1.0] {
            let t2 = [
                tip[0] + side[0] * e * open * u,
                tip[1] + side[1] * e * open * u,
            ];
            b.part(hand, t2, 0.24 * u, 0.16 * u, CHOPSTICK);
        }
        b.flat(hand, 1.0 * u, SKIN);
        b.flat([hand[0] - 0.7 * u, hand[1] + 0.5 * u], 0.45 * u, SKIN);
        // what hangs from them: a hank of noodles, long and dripping
        if up > 0.0 {
            for i in 0..6 {
                let o = (i as f64 - 2.5) * 0.4 * u;
                let mut pts = [[0.0; 2]; 7];
                for (j, q) in pts.iter_mut().enumerate() {
                    let y = j as f64 * 1.5 * u * (1.0 - 0.4 * up);
                    *q = [
                        tip[0]
                            + o * (1.0 + j as f64 * 0.15)
                            + (j as f64 * 1.9 + i as f64).sin() * 0.4 * u,
                        tip[1] + y,
                    ];
                }
                b.strand(&pts, 0.3 * u + 0.4, [0.45, 0.45, 0.42, 1.0]);
                b.strand(&pts, 0.3 * u, NOODLE);
            }
        }
        // a snap that caught nothing at speed throws up a splash
        if since < 0.35 && gu.last_caught == 0 && f.water * 0.9 > SLIP * 0.85 && up <= 0.0 {
            for i in 0..6 {
                let a = -0.9 - i as f64 * 0.27;
                let r = (1.2 + since * 16.0) * u;
                b.blob(
                    [dip[0] + a.cos() * r, dip[1] + a.sin() * r * 1.2],
                    0.4 * u * (1.0 - since / 0.35),
                    [0.66, 0.84, 0.94, 1.0],
                );
            }
        }
        bowl_arm(b, f, g, &p, m);
        // the asker, given what they asked for: delight, drawn as the cartoon drew it
        let joy = f.t - f.cheered;
        if f.asker == g && (0.0..1.1).contains(&joy) {
            for i in 0..7 {
                let a = -2.9 + i as f64 * 0.42;
                let r0 = (5.6 + joy * 3.0) * u;
                let r1 = r0 + 2.4 * u * (1.0 - joy / 1.1);
                b.line(
                    [p.head[0] + a.cos() * r0, p.head[1] + a.sin() * r0],
                    [p.head[0] + a.cos() * r1, p.head[1] + a.sin() * r1],
                    0.4 * u,
                    INK_C,
                );
            }
        }
    }
}

/// An arm in a kimono's sleeve: the upper arm in the cloth, the wide sleeve (tamoto) hanging full under
/// the elbow, the forearm coming bare out of its mouth and tapering to the wrist, all one shape under one
/// line.
fn arm(
    b: &mut Brush,
    shoulder: [f64; 2],
    elbow: [f64; 2],
    wrist: [f64; 2],
    u: f64,
    cloth: [f32; 4],
) {
    let mouth = lerp(elbow, wrist, 0.55);
    let drop = lerp(elbow, mouth, 0.45);
    b.figure(|b| {
        b.part(wrist, mouth, 0.7 * u, 0.9 * u, SKIN);
        b.part(shoulder, elbow, 1.35 * u, 1.25 * u, cloth);
        b.part(elbow, mouth, 1.25 * u, 1.7 * u, cloth);
        b.part(
            drop,
            [drop[0] - 0.2 * u, drop[1] + 1.5 * u],
            1.3 * u,
            1.1 * u,
            cloth,
        );
    });
}

/// Where a guest's bowl is held: high for the asker, in the lap otherwise.
fn bowl_at(p: &Pose) -> [f64; 2] {
    let u = p.u;
    if p.mood == Mood::Asking {
        [p.head[0] - 4.8 * u, p.head[1] - 6.6 * u]
    } else if p.mood == Mood::Dismayed {
        [p.sh[0] - 3.4 * u, p.sh[1] + 1.8 * u]
    } else {
        [p.sh[0] - 3.8 * u, p.sh[1] + 2.8 * u]
    }
}

fn bowl_arm(b: &mut Brush, f: &Flume, g: usize, p: &Pose, m: Moment) {
    let k = &KINDS[g];
    let u = p.u;
    let shoulder = [p.sh[0] - 2.4 * u, p.sh[1] + 0.9 * u];
    let bowl = bowl_at(p);
    let out = if p.mood == Mood::Asking { 4.2 } else { 2.8 };
    let elbow = [
        shoulder[0] - out * u,
        (shoulder[1] + bowl[1]) * 0.5 + 1.2 * u,
    ];
    arm(b, shoulder, elbow, [bowl[0], bowl[1] + 1.6 * u], u, k.cloth);
    // a bowl just handed to the tray is not in the hand (a fresh one comes with the next bundle)
    let since = f.t - f.settled_at;
    let given = f.last_asker == g && f.last_fill >= BOWL && since > FLY_FROM && since < BOW + 0.3;
    if given {
        return;
    }
    let big = if p.mood == Mood::Asking { 1.5 } else { 1.0 };
    // what the asker has of this bundle, heaped: what counts
    let heap = if f.asker == g && playing(f) {
        let b = match f.phase {
            Phase::Playing(b) => b.min(BUNDLES - 1),
            _ => 0,
        };
        (f.fills[b] as f64).min(1.0)
    } else {
        (f.guests[g].eaten as f64 / 40.0).min(0.7)
    };
    bowl_shape(b, bowl, 1.9 * u * big, heap, None);
    b.flat([bowl[0] + 1.2 * u * big, bowl[1] + 0.9 * u], 0.8 * u, SKIN);
    if p.mood == Mood::Asking {
        // the cartoon's lines round a held-up bowl, drawn again each drawing
        for i in 0..5 {
            let a = -2.6 + i as f64 * 0.55 + ((m.drawing as f64) * 1.3 + i as f64).sin() * 0.1;
            let r0 = 4.4 * u;
            let r1 = 6.8 * u;
            let c = [bowl[0], bowl[1] - 0.5 * u];
            b.line(
                [c[0] + a.cos() * r0, c[1] + a.sin() * r0],
                [c[0] + a.cos() * r1, c[1] + a.sin() * r1],
                0.38 * u,
                INK_C,
            );
        }
    }
}

/// Where a guest's bowl is now (for the one that flies from it to the tray).
pub fn bowl_of(v: &View, f: &Flume, g: usize, m: Moment) -> [f64; 2] {
    bowl_at(&pose(v, f, g, m))
}
