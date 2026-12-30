//! The guests along the flume and the players' stacks of bowls, on cels as `cels.rs`: round, soft-toned
//! people as Masaoka drew his (a big head, the cel's modelling in two tones), each with a face that shows
//! the game: the guest who asks holds a bowl up and leans in, a mouthful is slurped, a bundle that fed its
//! asker is bowed for and its bowl set on the player's stack, and the asker's noodles in another's mouth
//! are a loss, plain on the asker's face.

use crate::cels::{trough, Brush, Moment, INK, INK_C, NOODLE};
use crate::flume::{bowls, Flume, Phase, Where, AT, BOWL, BUNDLES, GUESTS, LIFT, SLIP};
use crate::look::View;

const SKIN: [f32; 4] = [0.96, 0.82, 0.70, 1.0];
const CHEEK: [f32; 4] = [0.95, 0.55, 0.50, 0.55];
const HAIR: [f32; 4] = [0.12, 0.10, 0.10, 1.0];
const GREY_HAIR: [f32; 4] = [0.78, 0.78, 0.76, 1.0];
pub const WOOD: [f32; 4] = [0.64, 0.46, 0.27, 1.0];
const VERMILION: [f32; 4] = [0.86, 0.30, 0.16, 1.0];
const PORCELAIN: [f32; 4] = [0.97, 0.97, 0.95, 1.0];
const COBALT: [f32; 4] = [0.20, 0.30, 0.64, 1.0];
const CHOPSTICK: [f32; 4] = [0.82, 0.68, 0.44, 1.0];
const WHITE: [f32; 4] = [0.98, 0.98, 0.96, 1.0];

/// How long the asker bows for a bundle that fed them (s), and when their bowl flies to the stack.
pub const BOW: f64 = 1.2;
const FLY_FROM: f64 = 0.35;
const FLY: f64 = 0.6;
/// How long a loss shows on the asker's face (s).
const DISMAY: f64 = 1.6;

/// Each guest: their size, the garment's paint, its sash, and how their hair is done.
struct Kind {
    size: f64,
    cloth: [f32; 4],
    sash: [f32; 4],
    look: Look,
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Bob,
    Bun,
    Hat,
    Ribbon,
}

const KINDS: [Kind; GUESTS] = [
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

fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn ease(k: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// What a guest is doing now, as their face and body show it.
#[derive(Clone, Copy, PartialEq)]
enum Mood {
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

/// A guest's body as drawn now: hips, shoulders, head, the unit.
struct Pose {
    u: f64,
    sh: [f64; 2],
    head: [f64; 2],
    mood: Mood,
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
    Pose { u, sh, head, mood }
}

/// The guests' bodies and heads, behind the flume.
pub fn bodies(b: &mut Brush, v: &View, f: &Flume, m: Moment) {
    for g in 0..GUESTS {
        let k = &KINDS[g];
        let p = pose(v, f, g, m);
        let u = p.u;
        let hips = v.seat(g);
        // the kimono: round, its sleeves wide, the sash across, the collar's crossing
        b.blob([hips[0], hips[1] - 1.5 * u], 4.6 * u, k.cloth);
        b.bar([hips[0], hips[1] - 2.0 * u], p.sh, 3.6 * u, k.cloth);
        b.line(
            [p.sh[0] - 3.6 * u, hips[1] - 2.6 * u],
            [p.sh[0] + 3.6 * u, hips[1] - 2.9 * u],
            0.9 * u,
            k.sash,
        );
        b.line(
            [p.sh[0] - 1.5 * u, p.sh[1] - 0.4 * u],
            [p.sh[0] + 0.5 * u, p.sh[1] + 3.0 * u],
            0.45 * u,
            WHITE,
        );
        b.line(
            [p.sh[0] + 1.5 * u, p.sh[1] - 0.4 * u],
            [p.sh[0] - 0.2 * u, p.sh[1] + 2.4 * u],
            0.4 * u,
            WHITE,
        );
        head(b, &p, k.look, m);
    }
}

fn head(b: &mut Brush, p: &Pose, look: Look, m: Moment) {
    let (h, u) = (p.head, p.u);
    hair_behind(b, h, u, look);
    b.blob(h, 4.0 * u, SKIN);
    hair_front(b, h, u, look);
    // cheeks, rosier when eating
    let puff = if p.mood == Mood::Eating { 1.25 } else { 1.0 };
    for e in [-1.0, 1.0] {
        b.wash(
            [h[0] + e * 2.2 * u + 0.6 * u, h[1] + 1.2 * u],
            [h[0] + e * 2.2 * u + 0.6 * u, h[1] + 1.2 * u],
            0.75 * u * puff,
            0.5 * u,
            CHEEK,
        );
    }
    eyes(b, p, m);
    mouth(b, p, m);
    if p.mood == Mood::Dismayed {
        gloom(b, h, u, m);
    }
}

/// The cartoon's little rain cloud over a glum head, raining on it a drawing at a time.
fn gloom(b: &mut Brush, h: [f64; 2], u: f64, m: Moment) {
    let c = [h[0] + 0.4 * u, h[1] - 7.6 * u];
    let grey = [0.46, 0.48, 0.52, 1.0];
    for (dx, dy, r) in [(-1.9, 0.4, 1.4), (0.0, -0.5, 1.9), (1.9, 0.3, 1.5)] {
        b.blob([c[0] + dx * u, c[1] + dy * u], r * u, grey);
    }
    for i in 0..3 {
        let x = c[0] + (i as f64 - 1.0) * 1.5 * u;
        let k = ((m.drawing as f64 * 0.5 + i as f64 * 0.37).fract()) * 2.4 * u;
        let y = c[1] + 1.8 * u + k;
        b.line(
            [x, y],
            [x - 0.2 * u, y + 0.9 * u],
            0.22 * u,
            [0.62, 0.78, 0.92, 1.0],
        );
    }
}

/// The eyes as the mood shows them (and a loss's brows and sweat).
fn eyes(b: &mut Brush, p: &Pose, m: Moment) {
    let (h, u) = (p.head, p.u);
    let look_x = 0.6 * u;
    let eye_y = h[1] - 0.1 * u;
    match p.mood {
        Mood::Eating | Mood::Bowing(_) => {
            // shut in contentment: two little arches
            for e in [-1.0, 1.0] {
                let c = [h[0] + e * 1.4 * u + look_x, eye_y];
                b.line(
                    [c[0] - 0.6 * u, c[1] + 0.2 * u],
                    [c[0], c[1] - 0.3 * u],
                    0.24 * u,
                    INK_C,
                );
                b.line(
                    [c[0], c[1] - 0.3 * u],
                    [c[0] + 0.6 * u, c[1] + 0.2 * u],
                    0.24 * u,
                    INK_C,
                );
            }
        }
        _ => {
            for e in [-1.0, 1.0] {
                let c = [h[0] + e * 1.4 * u + look_x, eye_y];
                let tall = if p.mood == Mood::Asking { 0.5 } else { 0.35 };
                b.line(
                    [c[0], c[1] - tall * u],
                    [c[0], c[1] + tall * u],
                    0.42 * u,
                    INK_C,
                );
                b.disc([c[0] - 0.12 * u, c[1] - 0.2 * u], 0.14 * u, WHITE);
            }
        }
    }
    if p.mood == Mood::Dismayed {
        // brows up in the middle, a little sweat
        for e in [-1.0, 1.0] {
            let c = [h[0] + e * 1.4 * u + look_x, eye_y - 1.3 * u];
            b.line(
                [c[0] - e * 0.5 * u, c[1] - 0.35 * u],
                [c[0] + e * 0.6 * u, c[1] + 0.2 * u],
                0.2 * u,
                INK_C,
            );
        }
        let wob = ((m.drawing as f64) * 1.1).sin() * 0.2 * u;
        b.blob(
            [h[0] + 4.4 * u, h[1] - 2.0 * u + wob],
            0.55 * u,
            [0.70, 0.86, 0.96, 1.0],
        );
    }
}

/// The mouth as the mood shows it: eager, slurping, aghast or smiling.
fn mouth(b: &mut Brush, p: &Pose, m: Moment) {
    let (h, u) = (p.head, p.u);
    let mouth = [h[0] + 0.8 * u, h[1] + 1.9 * u];
    match p.mood {
        Mood::Asking => b.blob(mouth, 0.7 * u, [0.55, 0.18, 0.16, 1.0]),
        Mood::Eating => {
            b.disc(mouth, 0.75 * u, [0.45, 0.12, 0.12, 1.0]);
            // the slurp: noodles drawn in, and the cartoon's lines for the sound of it
            for i in 0..3 {
                let x = mouth[0] - 0.3 * u + i as f64 * 0.3 * u;
                b.line(
                    [x, mouth[1]],
                    [x + 0.1 * u, mouth[1] + 2.6 * u],
                    0.14 * u,
                    NOODLE,
                );
            }
            let wig = ((m.drawing as f64) * 2.1).sin() * 0.3 * u;
            for i in 0..3 {
                let a = 0.2 + i as f64 * 0.45;
                let r0 = 1.6 * u + wig;
                let c = [mouth[0] + 0.6 * u, mouth[1]];
                b.line(
                    [c[0] + a.cos() * r0, c[1] - a.sin() * r0 * 0.6],
                    [
                        c[0] + a.cos() * (r0 + 1.2 * u),
                        c[1] - a.sin() * (r0 + 1.2 * u) * 0.6,
                    ],
                    0.16 * u,
                    INK_C,
                );
            }
        }
        Mood::Dismayed => b.ring(mouth, 0.4 * u, 0.2 * u, INK_C),
        _ => {
            // a small smile
            b.line(
                [mouth[0] - 0.6 * u, mouth[1] - 0.15 * u],
                [mouth[0], mouth[1] + 0.15 * u],
                0.18 * u,
                INK_C,
            );
            b.line(
                [mouth[0], mouth[1] + 0.15 * u],
                [mouth[0] + 0.6 * u, mouth[1] - 0.15 * u],
                0.18 * u,
                INK_C,
            );
        }
    }
}

fn hair_behind(b: &mut Brush, head: [f64; 2], u: f64, look: Look) {
    match look {
        Look::Bob => b.blob([head[0], head[1] - 0.3 * u], 4.4 * u, HAIR),
        Look::Bun => {
            b.blob([head[0] - 0.8 * u, head[1] - 4.0 * u], 1.9 * u, GREY_HAIR);
            b.blob([head[0], head[1] - 0.6 * u], 4.2 * u, GREY_HAIR);
        }
        Look::Ribbon => {
            b.blob([head[0] - 0.4 * u, head[1] - 0.3 * u], 4.3 * u, HAIR);
            for c in [[-3.9, -2.9], [-2.4, -4.1]] {
                b.blob(
                    [head[0] + c[0] * u, head[1] + c[1] * u],
                    1.4 * u,
                    [0.86, 0.30, 0.34, 1.0],
                );
            }
        }
        Look::Hat => {}
    }
}

fn hair_front(b: &mut Brush, head: [f64; 2], u: f64, look: Look) {
    match look {
        // the fringe cut straight
        Look::Bob => b.line(
            [head[0] - 2.8 * u, head[1] - 2.3 * u],
            [head[0] + 2.8 * u, head[1] - 2.3 * u],
            1.3 * u,
            HAIR,
        ),
        Look::Ribbon => b.line(
            [head[0] - 2.6 * u, head[1] - 2.6 * u],
            [head[0] + 2.4 * u, head[1] - 3.0 * u],
            1.1 * u,
            HAIR,
        ),
        Look::Bun => b.line(
            [head[0] - 2.8 * u, head[1] - 2.5 * u],
            [head[0] + 2.6 * u, head[1] - 2.9 * u],
            0.9 * u,
            GREY_HAIR,
        ),
        Look::Hat => {
            let straw = [0.90, 0.80, 0.50, 1.0];
            b.bar(
                [head[0] - 6.4 * u, head[1] - 2.4 * u],
                [head[0] + 6.4 * u, head[1] - 2.4 * u],
                0.85 * u,
                straw,
            );
            b.blob([head[0], head[1] - 3.6 * u], 2.9 * u, straw);
            b.line(
                [head[0] - 2.8 * u, head[1] - 2.9 * u],
                [head[0] + 2.8 * u, head[1] - 2.9 * u],
                0.55 * u,
                [0.3, 0.2, 0.12, 1.0],
            );
        }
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
        let shoulder = [p.sh[0] + 2.8 * u, p.sh[1] + 0.8 * u];
        let elbow = [
            (shoulder[0] + hand[0]) * 0.5 + 2.4 * u,
            (shoulder[1] + hand[1]) * 0.5 + 1.5 * u,
        ];
        // the arm, then the wide sleeve hanging from it
        b.bar(shoulder, elbow, 1.3 * u, k.cloth);
        sleeve(b, shoulder, elbow, u, k.cloth);
        b.bar(elbow, hand, 1.15 * u, SKIN);
        // the chopsticks: open while waiting, shut just after a snap
        let gu = &f.guests[g];
        let since = f.t - gu.last_snap;
        let open = if since < 0.14 { 0.15 } else { 0.9 };
        for e in [-1.0, 1.0] {
            let t2 = [
                tip[0] + side[0] * e * open * u,
                tip[1] + side[1] * e * open * u,
            ];
            b.line(hand, t2, 0.32 * u + 0.3, INK_C);
            b.line(hand, t2, 0.2 * u, CHOPSTICK);
        }
        b.blob(hand, 1.1 * u, SKIN);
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

/// A kimono's sleeve (tamoto): the cloth hanging full under the arm, the forearm coming out of its mouth,
/// painted as the body is, with the fold where it hangs.
fn sleeve(b: &mut Brush, shoulder: [f64; 2], elbow: [f64; 2], u: f64, cloth: [f32; 4]) {
    let mid = lerp(shoulder, elbow, 0.55);
    let c = [mid[0], mid[1] + 1.5 * u];
    b.blob(c, 2.7 * u, cloth);
    b.line(
        [c[0] - 1.2 * u, c[1] - 1.4 * u],
        [c[0] + 0.3 * u, c[1] + 1.2 * u],
        0.18 * u,
        crate::cels::shade(cloth),
    );
}

/// Where a guest's bowl is held: high for the asker, in the lap otherwise.
fn bowl_at(p: &Pose) -> [f64; 2] {
    let u = p.u;
    if p.mood == Mood::Asking {
        [p.head[0] - 3.6 * u, p.head[1] - 7.0 * u]
    } else if p.mood == Mood::Dismayed {
        [p.sh[0] - 3.4 * u, p.sh[1] + 1.8 * u]
    } else {
        [p.sh[0] - 3.8 * u, p.sh[1] + 2.8 * u]
    }
}

fn bowl_arm(b: &mut Brush, f: &Flume, g: usize, p: &Pose, m: Moment) {
    let k = &KINDS[g];
    let u = p.u;
    let shoulder = [p.sh[0] - 2.8 * u, p.sh[1] + 0.8 * u];
    let bowl = bowl_at(p);
    let elbow = [
        shoulder[0] - 2.8 * u,
        (shoulder[1] + bowl[1]) * 0.5 + 1.2 * u,
    ];
    b.bar(shoulder, elbow, 1.3 * u, k.cloth);
    sleeve(b, shoulder, elbow, u, k.cloth);
    b.bar(elbow, [bowl[0], bowl[1] + 1.6 * u], 0.95 * u, SKIN);
    // a bowl just handed to the stack is not in the hand (a fresh one comes with the next bundle)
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

/// A porcelain bowl seen from the side (`r` its half width), a cobalt band round it, `heap` of noodles
/// heaped in it (0 .. 1), and maybe a player's pattern on its band.
fn bowl_shape(b: &mut Brush, c: [f64; 2], r: f64, heap: f64, player: Option<usize>) {
    if heap > 0.02 {
        let h = r * (0.25 + 0.55 * heap.sqrt());
        b.blob([c[0], c[1] - r * 0.15], h, NOODLE);
        for i in 0..3 {
            let y = c[1] - r * 0.15 - h * (0.1 + 0.25 * i as f64);
            b.line(
                [c[0] - h * 0.6, y],
                [c[0] + h * 0.6, y - h * 0.15],
                (r * 0.03).max(0.3),
                [0.80, 0.79, 0.72, 1.0],
            );
        }
    }
    // the body, rim to foot: rounded in, as a bowl turned on the wheel
    let rows = [
        (0.98, -0.12),
        (0.92, 0.08),
        (0.8, 0.26),
        (0.62, 0.42),
        (0.4, 0.54),
    ];
    for (k, col) in [(r * 0.11 + INK, INK_C), (r * 0.11, PORCELAIN)] {
        for (wd, y) in rows {
            b.line(
                [c[0] - r * wd, c[1] + r * y],
                [c[0] + r * wd, c[1] + r * y],
                k,
                col,
            );
        }
        b.line(
            [c[0] - r * 0.3, c[1] + r * 0.64],
            [c[0] + r * 0.3, c[1] + r * 0.64],
            k,
            col,
        );
    }
    b.wash(
        [c[0] - r * 0.5, c[1] + r * 0.05],
        [c[0] - r * 0.2, c[1] + r * 0.3],
        r * 0.08,
        r * 0.08,
        [1.0, 1.0, 1.0, 0.8],
    );
    b.line(
        [c[0] - r * 0.86, c[1] + r * 0.12],
        [c[0] + r * 0.86, c[1] + r * 0.12],
        r * 0.06,
        COBALT,
    );
    if let Some(pl) = player {
        mark(b, [c[0], c[1] + r * 0.12], r * 0.7, r * 0.08, pl);
    }
}

/// A player's mark along a band: stripes, dots, checks or waves, in vermilion.
fn mark(b: &mut Brush, c: [f64; 2], half: f64, r: f64, player: usize) {
    let n = 5u32;
    for i in 0..n {
        let x = c[0] - half + half * 2.0 * (i as f64 + 0.5) / n as f64;
        let y = c[1];
        match player % 4 {
            0 => b.line([x, y - r * 1.6], [x, y + r * 1.6], r * 0.7, VERMILION),
            1 => b.disc([x, y], r * 1.2, VERMILION),
            2 => {
                let o = if i.is_multiple_of(2) { -r } else { r };
                b.line(
                    [x - r * 1.2, y + o],
                    [x + r * 1.2, y + o],
                    r * 0.9,
                    VERMILION,
                );
            }
            _ => b.ring([x, y + r * 1.2], r * 1.8, r * 0.5, VERMILION),
        }
    }
}

/// A player's place on the boards: a wooden tray in their mark with the bowls their round fed stacked on
/// it, the next bowl flying to it; `places` bowls' outlines drawn faint where none was earned (a round's
/// tray shown in the middle: what it could have held).
pub fn stack(
    b: &mut Brush,
    c: [f64; 2],
    half: f64,
    player: usize,
    n: usize,
    places: usize,
    flying: Option<([f64; 2], f64)>,
) {
    let r = half * 0.62;
    // its shadow on the boards
    b.wash(
        [c[0] - half * 0.9, c[1] + r * 1.0],
        [c[0] + half * 0.9, c[1] + r * 1.0],
        r * 0.22,
        r * 0.25,
        [0.18, 0.12, 0.07, 0.45],
    );
    // the tray: a low board on two feet, the player's mark along its edge
    b.bar(
        [c[0] - half * 0.7, c[1] + r * 0.7],
        [c[0] - half * 0.7, c[1] + r * 0.95],
        r * 0.1,
        WOOD,
    );
    b.bar(
        [c[0] + half * 0.7, c[1] + r * 0.7],
        [c[0] + half * 0.7, c[1] + r * 0.95],
        r * 0.1,
        WOOD,
    );
    b.bar(
        [c[0] - half, c[1] + r * 0.62],
        [c[0] + half, c[1] + r * 0.62],
        r * 0.1,
        WOOD,
    );
    b.line(
        [c[0] - half, c[1] + r * 0.5],
        [c[0] + half, c[1] + r * 0.5],
        r * 0.05,
        [0.80, 0.64, 0.42, 1.0],
    );
    mark(b, [c[0], c[1] + r * 0.66], half * 0.8, r * 0.035, player);
    let step = r * 0.56;
    for i in 0..n.min(BUNDLES) {
        let at = [
            c[0] + ((i * 7 % 3) as f64 - 1.0) * r * 0.04,
            c[1] - step * i as f64,
        ];
        bowl_shape(b, at, r, 0.0, Some(player));
    }
    for i in n.min(BUNDLES)..places.min(BUNDLES) {
        ghost_bowl(b, [c[0], c[1] - step * i as f64], r);
    }
    if let Some((from, k)) = flying {
        let to = [c[0], c[1] - step * n.min(BUNDLES) as f64];
        let k = ease(k);
        let at = [
            from[0] + (to[0] - from[0]) * k,
            from[1] + (to[1] - from[1]) * k - (k * std::f64::consts::PI).sin() * half * 1.2,
        ];
        bowl_shape(b, at, r * (0.7 + 0.3 * k), 0.0, Some(player));
    }
}

/// A bowl's outline in chalk, faint and broken: a place on the tray that no bundle filled.
fn ghost_bowl(b: &mut Brush, c: [f64; 2], r: f64) {
    let col = [0.96, 0.95, 0.90, 0.42];
    let w = (r * 0.045).max(0.5);
    let n = 14;
    for i in 0..n {
        if i % 2 == 1 {
            continue;
        }
        let pt = |k: f64| {
            let a = std::f64::consts::PI * k;
            [
                c[0] - a.cos() * r * 0.98,
                c[1] - r * 0.12 + a.sin() * r * 0.72,
            ]
        };
        b.line(
            pt(i as f64 / n as f64),
            pt((i + 1) as f64 / n as f64),
            w,
            col,
        );
    }
    for i in 0..5 {
        let x = c[0] - r * 0.98 + r * 1.96 * (i as f64 * 2.0 + 0.5) / 10.0;
        b.line(
            [x, c[1] - r * 0.12],
            [x + r * 0.18, c[1] - r * 0.12],
            w,
            col,
        );
    }
}

/// Where a guest's bowl is now (for the one that flies from it to the stack).
pub fn bowl_of(v: &View, f: &Flume, g: usize, m: Moment) -> [f64; 2] {
    bowl_at(&pose(v, f, g, m))
}

/// The bowl in flight to the stack, if one is (0 .. 1 of the way).
pub fn flight(f: &Flume) -> Option<f64> {
    let since = f.t - f.settled_at;
    (f.last_fill >= BOWL && since > FLY_FROM && since < FLY_FROM + FLY && f.player.is_some())
        .then(|| (since - FLY_FROM) / FLY)
}

/// The bowls a round has put on its stack so far (one still flying not yet).
pub fn landed(f: &Flume) -> usize {
    let n = bowls(&f.fills[..f.settled.min(BUNDLES)]);
    if flight(f).is_some() || (f.t - f.settled_at) <= FLY_FROM && f.last_fill >= BOWL {
        n.saturating_sub(1)
    } else {
        n
    }
}
