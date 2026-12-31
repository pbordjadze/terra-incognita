//! What moves in the picture, painted over the photograph each film frame before the film takes it: the
//! man with the hammer, the hammers' strokes, the chips and dust they knock off, the pale bruises a
//! hammer leaves on a ringer, and the recording horn at the edge of the frame, as Dickson's stood in his.
//! Everything is a grey of the colour-blind film: the dark coat near black, the face darker than the eye
//! would see it, the steel and the fresh bruises pale.

use crate::field::{Field, Rock, EYE};
use crate::player::{Player, STROKE};
use crate::shade;
use toy_kit::paint::Painter;

/// How the screen is laid out for the overlay: sheet pixels and the view's aspect.
#[derive(Clone, Copy)]
pub struct View {
    pub size: [f32; 2],
    pub aspect: f32,
}

impl View {
    /// A world point on the sheet (pixels), and pixels a metre there.
    pub fn at(&self, p: [f32; 3]) -> Option<([f32; 2], f32)> {
        let (uv, f) = Field::project(p, self.aspect)?;
        let th = crate::field::tan_half(self.aspect);
        let scale = self.size[1] / (2.0 * th * f);
        Some(([uv[0] * self.size[0], uv[1] * self.size[1]], scale))
    }
}

fn grey(v: f32, a: f32) -> [f32; 4] {
    [v, v, v, a]
}

/// A mote: a chip of rind or a puff of dust, flying (sheet px, px/s).
#[derive(Clone, Copy, Debug)]
pub struct Mote {
    pub p: [f32; 2],
    pub v: [f32; 2],
    pub age: f32,
    pub life: f32,
    pub size: f32,
    /// dust (a soft puff) or a chip (a hard speck)
    pub dust: bool,
}

/// A stroke of a reader's hammer: where it landed (sheet px), when, the scale there, steel or wood.
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub at: [f32; 2],
    pub t: f64,
    pub scale: f32,
    pub steel: bool,
    /// it rang (the hammer jumps back off it) or thudded (the blow stops dead)
    pub rings: bool,
}

/// A bruise on a ringer where the steel struck it (world).
#[derive(Clone, Copy, Debug)]
pub struct Bruise {
    pub p: [f32; 3],
    pub size: f32,
}

/// The man's feet now (world): on his boulder, or between two as he climbs.
pub fn feet(field: &Field, pl: &Player, t: f64) -> [f32; 3] {
    let top = |r: &Rock| [r.c[0] - 0.2, r.c[1] + r.r[1] * 0.92, r.c[2]];
    let here = top(&field.rocks[pl.stand().rock]);
    match pl.climb {
        Some((from, since)) => {
            let a = top(&field.rocks[pl.stands[from].rock]);
            let u = ((t - since) / 1.6).clamp(0.0, 1.0) as f32;
            let e = u * u * (3.0 - 2.0 * u);
            let hop = (u * std::f32::consts::PI * 3.0).sin().abs() * 0.25;
            [
                a[0] + (here[0] - a[0]) * e,
                a[1] + (here[1] - a[1]) * e + hop,
                a[2] + (here[2] - a[2]) * e,
            ]
        }
        None => here,
    }
}

/// The man: legs, coat, collar, face, bowler, the hammer arm swinging at his next rock.
pub fn man(p: &mut Painter, v: &View, field: &Field, pl: &Player, t: f64, steel: bool) {
    let f = feet(field, pl, t);
    let Some((base, s)) = v.at(f) else { return };
    let up = |m: f32, side: f32| [base[0] + side * s, base[1] - m * s];
    // where he's aiming, on the sheet
    let target = pl
        .aim
        .and_then(|k| {
            let r = &field.rocks[k];
            v.at([r.c[0], r.c[1] + r.r[1] * 0.8, r.c[2]])
        })
        .map(|(q, _)| q);
    // how far through the stroke: 0 raised, 1 on the stone, then the rebound
    let phase = ((t - (pl.lands - STROKE)) / STROKE) as f32;
    // the stroke: the hammer comes up (lift), swings down onto the stone (swing), bounces, and is
    // lowered again until the next
    let live = target.is_some() && (0.0..2.4).contains(&phase);
    let (lift, swing) = if !live {
        (0.0, 0.0)
    } else if phase < 0.35 {
        // straight on from a stroke just made, the hammer is already up
        let quick = pl.lands - pl.prev < 0.75;
        (if quick { 1.0 } else { phase / 0.35 }, 0.0)
    } else if phase < 1.0 {
        (1.0, ((phase - 0.35) / 0.65).powi(2))
    } else if phase < 1.5 {
        (1.0, 1.0 - (phase - 1.0) * 1.1)
    } else {
        (
            1.0 - (phase - 1.5) / 0.9,
            0.45 * (1.0 - (phase - 1.5) / 0.9),
        )
    };
    let toward = target
        .map(|q| ((q[0] - base[0]) / s).clamp(-1.0, 1.0))
        .unwrap_or(0.4);
    // he bends toward the stone as he strikes
    let bend = swing * 0.28;
    let hip = up(0.92 - bend * 0.3, 0.0);
    let neck = [
        hip[0] + toward * bend * s * 0.9,
        hip[1] - (0.6 - bend * 0.25) * s,
    ];
    // his shadow first, thrown up the stone to the right by the one sun, his height laid along it
    let foot = f;
    let sh = |h: f32| v.at(shade::cast(foot, h)).map(|x| x.0);
    if let (Some(a), Some(b), Some(c)) = (sh(0.0), sh(1.2), sh(1.75)) {
        shade::shadow(p, base, a, 0.3 * s, 0.5);
        shade::shadow(p, a, b, 0.34 * s, 0.5);
        shade::shadow(p, b, c, 0.18 * s, 0.5);
    }
    // legs, apart for balance on the stone: dark trousers, lit on the sun's side
    let w = 0.075 * s;
    shade::limb(p, up(0.0, -0.17), hip, w, 0.11, 1.0, 11);
    shade::limb(p, up(0.0, 0.15), hip, w, 0.11, 1.0, 12);
    // boots
    shade::limb(p, up(0.02, -0.22), up(0.02, -0.12), w * 0.9, 0.07, 1.0, 13);
    shade::limb(p, up(0.02, 0.1), up(0.02, 0.21), w * 0.9, 0.07, 1.0, 14);
    // the frock coat: shoulders to a skirt at the knee, a little flared, its panels the far side darker
    let coat = 0.12;
    // its skirts flaring behind, then the body of it over them as one solid in the sun
    for (i, k) in [1.0_f32, -1.0].iter().enumerate() {
        let top = [neck[0] + k * 0.08 * s, neck[1] + 0.1 * s];
        let hem = [hip[0] + k * 0.13 * s, hip[1] + 0.28 * s];
        shade::limb(p, top, hem, 0.08 * s, coat * 0.85, 1.0, 20 + i as u32);
    }
    shade::limb(
        p,
        [neck[0], neck[1] + 0.12 * s],
        [hip[0], hip[1] + 0.14 * s],
        0.14 * s,
        coat,
        1.0,
        25,
    );
    shade::limb(
        p,
        [neck[0] - 0.16 * s, neck[1] + 0.05 * s],
        [neck[0] + 0.16 * s, neck[1] + 0.05 * s],
        0.07 * s,
        coat,
        1.0,
        26,
    );
    // the other arm hangs
    shade::limb(
        p,
        [neck[0] - 0.14 * s, neck[1] + 0.05 * s],
        [hip[0] - 0.2 * s, hip[1] + 0.02 * s],
        0.05 * s,
        coat,
        1.0,
        27,
    );
    // collar and face
    let head = [neck[0] + toward * bend * 0.12 * s, neck[1] - 0.15 * s];
    face(p, neck, head, s);
    arm(p, neck, target, [lift, swing], s, steel);
}

/// His collar, face, beard and bowler, each a solid in the sun, the brim's shadow across his brow.
fn face(p: &mut Painter, neck: [f32; 2], head: [f32; 2], s: f32) {
    shade::limb(
        p,
        [neck[0] - 0.05 * s, neck[1] - 0.02 * s],
        [neck[0] + 0.05 * s, neck[1] - 0.02 * s],
        0.028 * s,
        0.7,
        1.0,
        28,
    );
    shade::ball(p, head, 0.1 * s, 0.4, 1.0);
    // his beard (it was 1890)
    shade::ball(p, [head[0], head[1] + 0.06 * s], 0.07 * s, 0.14, 1.0);
    // the bowler: crown and brim, the brim's shadow across his brow
    p.line(
        [head[0] - 0.09 * s, head[1] - 0.02 * s],
        [head[0] + 0.1 * s, head[1] - 0.02 * s],
        0.025 * s,
        0.04 * s,
        grey(0.05, 0.6),
    );
    shade::ball(p, [head[0], head[1] - 0.09 * s], 0.085 * s, 0.09, 1.0);
    shade::limb(
        p,
        [head[0] - 0.13 * s, head[1] - 0.05 * s],
        [head[0] + 0.13 * s, head[1] - 0.05 * s],
        0.02 * s,
        0.08,
        1.0,
        29,
    );
}

/// The hammer arm: raised behind the head, swung down at the stone (`swing` 0 raised, 1 on it).
fn arm(
    p: &mut Painter,
    neck: [f32; 2],
    target: Option<[f32; 2]>,
    pose: [f32; 2],
    s: f32,
    steel: bool,
) {
    let [lift, swing] = pose;
    // the hammer arm: raised behind the head, swung down to the stone
    let shoulder = [neck[0] + 0.15 * s, neck[1] + 0.05 * s];
    let raised = [shoulder[0] + 0.1 * s, shoulder[1] - 0.75 * s];
    let down = match target {
        Some(q) => {
            let d = [q[0] - shoulder[0], q[1] - shoulder[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1.0);
            let reach = l.min(1.0 * s);
            [
                shoulder[0] + d[0] / l * reach,
                shoulder[1] + d[1] / l * reach,
            ]
        }
        None => [shoulder[0] + 0.25 * s, shoulder[1] + 0.55 * s],
    };
    // at rest the hammer hangs by his side
    let rest = [shoulder[0] + 0.2 * s, shoulder[1] + 0.8 * s];
    let up = [
        rest[0] + (raised[0] - rest[0]) * lift,
        rest[1] + (raised[1] - rest[1]) * lift,
    ];
    let head_at = [
        up[0] + (down[0] - up[0]) * swing,
        up[1] + (down[1] - up[1]) * swing,
    ];
    let elbow = [
        (shoulder[0] + head_at[0]) * 0.5 + 0.08 * s,
        (shoulder[1] + head_at[1]) * 0.5,
    ];
    shade::limb(p, shoulder, elbow, 0.055 * s, 0.12, 1.0, 31);
    let hand = [
        elbow[0] + (head_at[0] - elbow[0]) * 0.55,
        elbow[1] + (head_at[1] - elbow[1]) * 0.55,
    ];
    shade::limb(p, elbow, hand, 0.048 * s, 0.12, 1.0, 32);
    shade::ball(p, hand, 0.04 * s, 0.38, 1.0);
    hammer(p, hand, head_at, s, steel, 1.0);
}

/// A hammer from the hand to its head (sheet px), `s` pixels a metre: an ash handle and a steel head (or a
/// wooden mallet's), each a solid in the sun.
pub fn hammer(p: &mut Painter, hand: [f32; 2], head: [f32; 2], s: f32, steel: bool, a: f32) {
    shade::limb(p, hand, head, 0.018 * s, 0.5, a, 41);
    let d = [head[0] - hand[0], head[1] - hand[1]];
    let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
    let n = [-d[1] / l, d[0] / l];
    let (half, thick, tone) = if steel {
        (0.068, 0.03, 0.55)
    } else {
        (0.085, 0.05, 0.42)
    };
    shade::limb(
        p,
        [head[0] - n[0] * half * s, head[1] - n[1] * half * s],
        [head[0] + n[0] * half * s, head[1] + n[1] * half * s],
        thick * s,
        tone,
        a,
        if steel { 42 } else { 43 },
    );
}

/// A reader's stroke: your own hammer, held from below the frame, bouncing off the stone where the finger
/// struck and swinging back out of the picture.
pub fn stroke(p: &mut Painter, v: &View, k: &Stroke, t: f64) {
    let age = (t - k.t) as f32;
    if !(0.0..0.45).contains(&age) {
        return;
    }
    // the hammer is in your hand near the lens: its size the screen's, whatever the stone's distance
    let s = v.size[1].min(v.size[0] * 2.0) * 0.55;
    // off a ringer the hammer springs back at once; on a dead rock it stops on the stone, then is lifted
    let lift = if k.rings {
        (age / 0.45).powf(0.6)
    } else {
        ((age - 0.12) / 0.33).max(0.0).powf(1.5) * 0.6
    };
    // the handle comes up from the bottom right, toward the stone
    let from = [v.size[0] * 0.92, v.size[1] * 1.05];
    // after the blow the head rebounds up and away
    let head = [
        k.at[0] + lift * 0.3 * s * 0.6,
        k.at[1] - lift * 0.45 * s * 0.6,
    ];
    // the handle back to the hand, and the forearm in its sleeve reaching in from below the lens: a
    // coat's grey, not a black, tapering off the frame
    let a = 1.0 - (age / 0.45).powi(3);
    let back = [from[0] - head[0], from[1] - head[1]];
    let bl = (back[0] * back[0] + back[1] * back[1]).sqrt().max(1.0);
    let ub = [back[0] / bl, back[1] / bl];
    let hand = [head[0] + ub[0] * 0.3 * s, head[1] + ub[1] * 0.3 * s];
    // the forearm runs off the frame, wider nearer the lens; the cuff a little paler than the coat
    let mid = [hand[0] + ub[0] * 0.35 * s, hand[1] + ub[1] * 0.35 * s];
    let off = [from[0] + ub[0] * 0.3 * s, from[1] + ub[1] * 0.3 * s];
    // the head's shadow on the stone, thrown right and up the field by the sun: under the head at the
    // blow, drawn off it as the hammer lifts
    let rise = lift * 0.45 * s * 0.6;
    let sh = [k.at[0] + rise * 1.1, k.at[1] - rise * 0.25];
    let half = 0.068 * s * 0.7;
    shade::shadow(
        p,
        [sh[0] - half * 0.8, sh[1] + half * 0.3],
        [sh[0] + half * 0.8, sh[1] - half * 0.3],
        0.06 * s * 0.7,
        0.5 * a * (1.0 - lift * 0.6),
    );
    shade::limb(p, mid, off, 0.055 * s, 0.24, a, 51);
    shade::limb(p, hand, mid, 0.036 * s, 0.27, a, 52);
    shade::limb(
        p,
        [hand[0] + ub[0] * 0.03 * s, hand[1] + ub[1] * 0.03 * s],
        [hand[0] + ub[0] * 0.07 * s, hand[1] + ub[1] * 0.07 * s],
        0.038 * s,
        0.36,
        a,
        53,
    );
    hammer(p, hand, head, s * 0.7, k.steel, a);
    shade::ball(p, hand, 0.028 * s, 0.42, a);
}

/// The chips, sparks and dust a blow knocks off at `q` (sheet px, `s` px a metre there), up to `most`.
pub fn knock(
    motes: &mut Vec<Mote>,
    rng: &mut crate::field::Rng,
    q: [f32; 2],
    s: f32,
    rings: bool,
    steel: bool,
    most: usize,
) {
    // a ringer: a few chips of rind spat up off the steel, each its own size, and a spark or two, no
    // dust (the blow is too quick and the rock springs back); a dead rock or a mallet: a puff of dust
    // squeezed out sideways along the stone from under the head, which hangs there and spreads
    let n = if rings { 4 + (steel as usize) * 2 } else { 6 };
    for i in 0..n {
        let spark = rings && steel && i >= 4;
        let (a, sp) = if spark {
            (rng.range(-2.4, -0.7), rng.range(1.8, 3.0) * s)
        } else if rings {
            (rng.range(-2.3, -0.8), rng.range(0.7, 1.7) * s)
        } else {
            // out to one side or the other, close to the stone's face
            let side = if i % 2 == 0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            let lean = rng.range(0.1, 0.45);
            (
                side + if side > 0.0 { lean } else { -lean },
                rng.range(0.4, 1.1) * s,
            )
        };
        let dust = !rings;
        let big = rng.range(0.6, 1.5);
        let start = if dust {
            [
                q[0] + rng.range(-0.03, 0.03) * s,
                q[1] + rng.range(-0.02, 0.01) * s,
            ]
        } else {
            q
        };
        if motes.len() < most {
            motes.push(Mote {
                p: start,
                v: [a.cos() * sp, a.sin() * sp],
                age: 0.0,
                life: if dust {
                    rng.range(1.2, 2.0)
                } else if spark {
                    0.12
                } else {
                    0.6
                },
                size: big
                    * if dust {
                        0.03 * s + 2.0
                    } else if spark {
                        0.005 * s + 1.0
                    } else {
                        0.01 * s + 1.2
                    },
                dust,
            });
        }
    }
}

/// The chips and dust: a chip a small solid, lit on its sun side (a pale fresh face, a dark rind); dust a
/// soft grey cloud that thins as it spreads.
pub fn motes(p: &mut Painter, motes: &[Mote]) {
    for m in motes {
        let u = (m.age / m.life).clamp(0.0, 1.0);
        if m.dust {
            p.disc(
                m.p,
                m.size * (1.0 + 2.2 * u.sqrt()),
                m.size * 1.8,
                grey(0.5, 0.42 * (1.0 - u)),
            );
        } else if m.size < 3.0 {
            p.disc(m.p, m.size, 0.7, grey(0.85, 1.0 - u * u));
        } else {
            shade::ball(p, m.p, m.size, 0.5, 1.0 - u * u);
        }
    }
}

/// The bruises on the ringers.
pub fn bruises(p: &mut Painter, v: &View, b: &[Bruise]) {
    for k in b {
        if let Some((q, s)) = v.at(k.p) {
            p.disc(q, (k.size * s).max(1.2), 1.0, grey(0.62, 0.55));
        }
    }
}

/// The recording horn reaching into the top corner, its bell toward the field as Dickson's was toward
/// his violin: a cone of tinned sheet rolled and soldered in sections, flaring to its bell, seen from the
/// side so its taper reads, its throat narrowing into the corner and the tube to the recorder off the frame.
pub fn horn(p: &mut Painter, v: &View) {
    let (w, h) = (v.size[0], v.size[1]);
    let u = w.min(h * 0.6);
    // from the throat to the bell: down and to the left
    let axis = [-0.8_f32, 0.6_f32];
    let side = [-axis[1], axis[0]];
    let len = 0.52 * u;
    let mouth = [w - 0.4 * u, 0.012 * h + 0.3 * u];
    let throat = [mouth[0] - axis[0] * len, mouth[1] - axis[1] * len];
    let big = 0.095 * u;
    let small = 0.01 * u;
    // the tube from the throat up out of the frame
    p.line(
        throat,
        [throat[0] + 0.05 * u, throat[1] - 0.3 * u],
        small * 1.6,
        1.0,
        grey(0.06, 1.0),
    );
    let n = 40;
    let radius = |k: f32| small + (big - small) * k.powf(2.8);
    let at = |k: f32, a: f32| {
        let r = radius(k);
        [
            throat[0] + axis[0] * len * k + side[0] * r * a,
            throat[1] + axis[1] * len * k + side[1] * r * a,
        ]
    };
    // along the cone in bands: its upper side (toward the sun) bright tin, its under side dark
    let bands = 14;
    for j in 0..bands {
        let mid = -1.0 + 2.0 * (j as f32 + 0.5) / bands as f32;
        let lit = 0.1 + 0.55 * (0.5 - 0.5 * mid).powf(1.4);
        for i in 0..n {
            let (k0, k1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let wide = radius(0.5 * (k0 + k1)) * 2.0 / bands as f32 * 1.2 + 0.6;
            // a soldered seam where two sections meet
            let seam = [0.4_f32, 0.7]
                .iter()
                .any(|s| (k0 - s).abs() < 0.5 / n as f32);
            // the tin dulled and spotted with age: its tone broken patch by patch, a few dark blooms of
            // tarnish where the solder's flux ran and fingers held it
            let hsh = crate::field::hash((j * 977 + i * 31) as u32 ^ 0x7A11);
            let patch = crate::field::hash((j / 3 * 97 + i / 4) as u32 ^ 0x51);
            let mottle = 0.82 + 0.3 * ((hsh & 0xFF) as f32 / 255.0)
                - 0.25 * ((patch & 0x3) == 0) as u8 as f32;
            let g = if seam { lit * 0.4 } else { lit * mottle };
            p.line(at(k0, mid), at(k1, mid), wide, 0.8, grey(g, 1.0));
        }
    }
    // the bell's mouth seen a little from the side: its dark inside, then the rolled rim round it
    let minor = big * 0.3;
    let rows = 14;
    for i in 0..rows {
        let s = -1.0 + 2.0 * (i as f32 + 0.5) / rows as f32;
        let half = (1.0 - s * s).max(0.0).sqrt() * big;
        let c = [
            mouth[0] + axis[0] * minor * s,
            mouth[1] + axis[1] * minor * s,
        ];
        p.line(
            [c[0] - side[0] * half, c[1] - side[1] * half],
            [c[0] + side[0] * half, c[1] + side[1] * half],
            minor * 2.0 / rows as f32 + 1.0,
            1.0,
            grey(0.03, 1.0),
        );
    }
    for i in 0..120 {
        let a = i as f32 / 120.0 * std::f32::consts::TAU;
        let q = [
            mouth[0] + side[0] * big * a.cos() + axis[0] * minor * a.sin(),
            mouth[1] + side[1] * big * a.cos() + axis[1] * minor * a.sin(),
        ];
        let lit = 0.3 + 0.45 * (-a.cos()).max(0.0);
        p.disc(q, 0.009 * u, 1.0, grey(lit, 1.0));
    }
    let _ = EYE;
}
