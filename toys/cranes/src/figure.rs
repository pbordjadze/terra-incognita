//! The figures on the cel: cranes, the coyote, a tossed stick, as an animator of 1915 would ink and paint
//! them. Each figure is a handful of parts (a segment thickened to a stroke, in metres about its feet); the
//! whole figure is inked first, every part a little fatter in black, then painted over in its colours, so
//! it stands in one clean black line. The paint is what was on the back of the cel: greys for the
//! body, a red forehead (stencilled red on the print, the film being blind to red), black bill and legs.

use crate::dawn::{Coyote, Flier};
use crate::roost::{Act, Air, Crane, Far, Who};
use crate::view::View;
use std::f32::consts::{PI, TAU};
use toy_kit::paint::Painter;

use crate::body::{flying, pose, standing, LAYERS, PEOPLE, STENCIL};
pub use crate::body::{Part, BUSTLE, CHEEK, CROWN, DARK, GREY, INK, WHITE};

fn part(a: [f32; 2], b: [f32; 2], r: f32, c: [f32; 4]) -> Part {
    Part {
        a,
        b,
        r,
        c,
        inked: true,
        layer: crate::body::BODY,
        fine: false,
    }
}

/// The forehead's stencil mark for whose crane it is: the roost's own a deep red, a person's brighter, the
/// reader's the brightest.
fn crown_of(who: Who) -> [f32; 4] {
    match who {
        Who::Me => STENCIL,
        Who::Other(_) => PEOPLE,
        Who::Wild => CROWN,
    }
}

/// The coyote, trotting, as parts about its feet.
fn coyote(k: &Coyote, out: &mut Vec<Part>) {
    let ph = k.t * TAU * 2.4;
    let fur = [0.52, 0.49, 0.46, 1.0];
    for (i, dx) in [(0, -0.25f32), (1, 0.22)] {
        let s = (ph + i as f32 * PI).sin() * 0.12;
        out.push(part([dx, 0.32], [dx + s, 0.0], 0.03, DARK));
    }
    out.push(part([-0.36, 0.42], [-0.68, 0.22], 0.07, fur));
    out.push(part([-0.3, 0.4], [0.28, 0.42], 0.14, fur));
    out.push(part([0.3, 0.46], [0.46, 0.55], 0.075, fur));
    out.push(part([0.5, 0.55], [0.66, 0.5], 0.035, fur));
    out.push(part([0.42, 0.62], [0.46, 0.72], 0.025, fur));
    for (i, dx) in [(0, -0.2f32), (1, 0.27)] {
        let s = (ph + 0.5 + i as f32 * PI).sin() * 0.12;
        out.push(part([dx, 0.32], [dx + s, 0.0], 0.032, fur));
    }
    out.push(Part {
        inked: false,
        ..part([0.52, 0.58], [0.52, 0.58], 0.012, INK)
    });
}

/// Puts a figure's parts on the cel at `feet` (px), `s` pixels a metre, facing `face`: layer by layer, far to
/// near, each inked (every part a little fatter in black) and then painted, so each layer keeps its own line
/// over the ones beneath. The fine lines over the paint only where the figure is big enough to hold them.
fn lay(p: &mut Painter, parts: &[Part], feet: [f32; 2], s: f32, face: f32, ppp: f32) {
    let ink = (0.012 * s).clamp(0.7 * ppp, 1.8 * ppp);
    let soft = 0.7;
    let fine = s > 55.0 * ppp;
    let to = |q: [f32; 2]| [feet[0] + q[0] * face * s, feet[1] - q[1] * s];
    for layer in 0..LAYERS {
        for q in parts.iter().filter(|q| q.layer == layer && q.inked) {
            p.line(to(q.a), to(q.b), q.r * s + ink, soft, INK);
        }
        for q in parts.iter().filter(|q| q.layer == layer) {
            if q.fine {
                if fine {
                    p.line(to(q.a), to(q.b), (q.r * s).max(0.45 * ppp), soft, INK);
                }
                continue;
            }
            p.line(to(q.a), to(q.b), (q.r * s).max(0.6), soft, q.c);
        }
    }
}

/// The parts made for each figure: kept, so a drawing allocates nothing new.
#[derive(Default)]
pub struct Figures {
    parts: Vec<Part>,
    /// the reader's rings on the water: how old each is (s)
    pub rings: Vec<f32>,
}

/// How long a ring runs out from the reader's crane (s).
pub const RING_LIFE: f32 = 1.6;

/// A ring on the water: a circle `r` px across seen flattened by `flat`, as a line of short strokes.
fn ellipse(p: &mut Painter, c: [f32; 2], r: f32, flat: f32, w: f32, col: [f32; 4]) {
    let n = 32;
    let at = |i: usize| {
        let a = i as f32 / n as f32 * TAU;
        [c[0] + a.cos() * r, c[1] + a.sin() * r * flat]
    };
    for i in 0..n {
        p.line(at(i), at(i + 1), w, 0.7, col);
    }
}

impl Figures {
    /// A crane of the near roost (or a person's, or the reader's).
    pub fn crane(&mut self, p: &mut Painter, v: &View, c: &Crane, t: f32, dry: bool) {
        let (y, x, z) = match c.air {
            Air::Landing { h, from, at } => {
                // gliding in from behind it and down, flattening out over the water
                let k = ((t - from) / (at - from).max(0.1)).clamp(0.0, 1.0);
                let (y, x) = crate::takeoff::gliding(c, h, k);
                (y, x, c.z)
            }
            Air::Ground | Air::Rising { .. } => (0.0, c.x, c.z),
            Air::Gone => return,
        };
        // the roost's own a little bigger and smaller than one another, as birds are
        let size = if c.who == Who::Wild {
            0.92 + 0.16 * ((c.seed >> 8) % 1000) as f32 / 1000.0
        } else {
            1.0
        };
        let s = v.scale(z) * size;
        let feet = v.at(x, y, z);
        if feet[1] - 2.2 * s > v.h || feet[0] + 1.5 * s < 0.0 || feet[0] - 1.5 * s > v.w {
            return;
        }
        self.parts.clear();
        if let Air::Landing { .. } = c.air {
            let f = Flier {
                p: [x, y, z],
                v: [0.0; 3],
                beat: 0.0,
                age: t,
                landing: true,
                who: c.who,
            };
            flying(&f, crown_of(c.who), &mut self.parts);
            let mid = v.at(x, y + 0.6, z);
            lay(p, &self.parts, mid, s, c.face, v.ppp);
            return;
        }
        let rising = crate::takeoff::progress(c, t);
        let ps = match rising {
            Some(u) => crate::takeoff::pose(u),
            None => pose(c, t),
        };
        if s * 1.2 < 9.0 * v.ppp {
            let up = [feet[0], feet[1] - ps.lift * s];
            small(p, up, s, c.face, c.act == Act::Sleep, v.ppp);
            return;
        }
        self.marks(p, v, c, feet, s, dry);
        if !dry && rising.is_none_or(|u| u < 0.25 || crate::takeoff::splashing(u)) {
            ripples(p, feet, s, v.ppp);
        }
        if let Some(u) = rising.filter(|&u| !dry && crate::takeoff::splashing(u)) {
            spray(p, feet, s, c.face, u, v.ppp);
        }
        standing(&ps, crown_of(c.who), &mut self.parts);
        lay(p, &self.parts, feet, s, c.face, v.ppp);
        if let Some((q, _)) = c.stick {
            stick(p, v, q, s, t);
        }
    }

    /// The marks on the water whose crane it is: the reader's rings, a person's one quiet ring.
    fn marks(&self, p: &mut Painter, v: &View, c: &Crane, feet: [f32; 2], s: f32, dry: bool) {
        let z = c.z;
        let flat = (v.eye / z).clamp(0.2, 0.9);
        let home = v.at(c.home[0], 0.0, c.home[1]);
        match c.who {
            // the reader's: rings running out from its feet, one at each touch and now and then besides
            Who::Me => {
                for &age in &self.rings {
                    let k = (age / RING_LIFE).clamp(0.0, 1.0);
                    let fade = (1.0 - k) * (1.0 - k);
                    if fade > 0.02 {
                        let col = [WHITE[0], WHITE[1], WHITE[2], fade];
                        let w = (0.008 * s * (1.0 - 0.4 * k)).max(0.7 * v.ppp);
                        ellipse(p, home, (0.16 + 0.55 * k) * s, flat, w, col);
                    }
                }
            }
            // a person's: a ring where it stands, steady and plain but grey beside the reader's white, and
            // one running out at each move
            Who::Other(_) if !dry => {
                let w = (0.011 * s).max(0.8 * v.ppp);
                ellipse(p, feet, 0.34 * s, flat, w, [0.86, 0.86, 0.86, 0.82]);
                let k = (c.ring / RING_LIFE).clamp(0.0, 1.0);
                let fade = 0.7 * (1.0 - k) * (1.0 - k);
                if fade > 0.02 {
                    let col = [WHITE[0], WHITE[1], WHITE[2], fade];
                    ellipse(p, feet, (0.3 + 0.6 * k) * s, flat, w, col);
                }
            }
            _ => {}
        }
    }

    pub fn flier(&mut self, p: &mut Painter, v: &View, f: &Flier) {
        let s = v.scale(f.p[2]);
        let at = v.at(f.p[0], f.p[1], f.p[2]);
        if at[1] + s < 0.0 || at[1] - s > v.h || at[0] + 1.5 * s < 0.0 || at[0] - 1.5 * s > v.w {
            return;
        }
        let face = if f.v[0] >= 0.0 { 1.0 } else { -1.0 };
        if s < 10.0 * v.ppp {
            let w = (TAU * f.beat).sin() * 0.5 * s;
            let r = (0.08 * s).max(0.7 * v.ppp);
            p.line(
                [at[0] - 0.4 * s, at[1]],
                [at[0] + 0.45 * s, at[1]],
                r,
                0.7,
                INK,
            );
            p.line(
                [at[0], at[1]],
                [at[0] - 0.3 * s * face, at[1] - w],
                r,
                0.7,
                INK,
            );
            return;
        }
        self.parts.clear();
        flying(f, crown_of(f.who), &mut self.parts);
        lay(p, &self.parts, at, s, face, v.ppp);
    }

    pub fn coyote(&mut self, p: &mut Painter, v: &View, k: &Coyote) {
        let s = v.scale(k.z);
        let at = v.at(k.x, 0.0, k.z);
        self.parts.clear();
        coyote(k, &mut self.parts);
        lay(p, &self.parts, at, s, k.vx.signum(), v.ppp);
    }
}

/// A crane too small for its parts: a body, a neck and its legs.
fn small(p: &mut Painter, feet: [f32; 2], s: f32, face: f32, asleep: bool, ppp: f32) {
    let ink = (0.04 * s).max(0.7 * ppp);
    let body = [feet[0] - 0.02 * s * face, feet[1] - 0.66 * s];
    let head = if asleep {
        [feet[0] + 0.05 * s * face, feet[1] - 0.86 * s]
    } else {
        [feet[0] + 0.24 * s * face, feet[1] - 1.12 * s]
    };
    p.line(feet, body, (0.02 * s).max(0.5 * ppp), 0.7, INK);
    p.line(
        [body[0] - 0.18 * s * face, body[1] + 0.03 * s],
        [body[0] + 0.14 * s * face, body[1]],
        0.12 * s + ink,
        0.7,
        INK,
    );
    p.line(
        [body[0] + 0.14 * s * face, body[1]],
        head,
        0.045 * s + ink,
        0.7,
        INK,
    );
    p.line(
        [body[0] - 0.18 * s * face, body[1] + 0.03 * s],
        [body[0] + 0.14 * s * face, body[1]],
        0.12 * s,
        0.7,
        GREY,
    );
    p.line(
        [body[0] + 0.14 * s * face, body[1]],
        head,
        0.045 * s,
        0.7,
        GREY,
    );
}

/// The stick a dancer tossed, turning in the air.
fn stick(p: &mut Painter, v: &View, q: [f32; 3], s: f32, t: f32) {
    let a = v.at(q[0], q[1], q[2]);
    let r = t * 9.0;
    let d = [r.cos() * 0.14 * s, r.sin() * 0.14 * s];
    p.line(
        [a[0] - d[0], a[1] - d[1]],
        [a[0] + d[0], a[1] + d[1]],
        (0.016 * s).max(0.8 * v.ppp),
        0.7,
        INK,
    );
}

/// The water kicked up behind a crane's running feet: a few white flecks, thrown back and falling.
fn spray(p: &mut Painter, feet: [f32; 2], s: f32, face: f32, u: f32, ppp: f32) {
    let r = (0.014 * s).max(0.7 * ppp);
    for k in 0..4 {
        let f = k as f32;
        let back = (0.12 + 0.1 * f + 0.4 * (u * 7.0 + f * 0.37).fract()) * s;
        let up = (0.05 + 0.06 * (f * 1.7 + u * 5.0).sin().abs()) * s;
        let a = [feet[0] - face * back, feet[1] - up];
        p.line(a, [a[0] - face * 0.05 * s, a[1] + 0.02 * s], r, 0.7, WHITE);
    }
}

/// White ripple marks where the legs meet the water.
fn ripples(p: &mut Painter, feet: [f32; 2], s: f32, ppp: f32) {
    let r = (0.012 * s).max(0.7 * ppp);
    for (a, b) in [(-0.3f32, -0.1f32), (0.1, 0.32)] {
        p.line(
            [feet[0] + a * s, feet[1] + 0.01 * s],
            [feet[0] + b * s, feet[1] + 0.01 * s],
            r,
            0.7,
            WHITE,
        );
    }
}

/// The far roost on its held sheet: each crane a few dabs.
pub fn far(p: &mut Painter, v: &View, f: &[Far]) {
    for c in f.iter().filter(|c| c.here) {
        let s = v.scale(c.z);
        let at = v.at(c.x, 0.0, c.z);
        if at[0] < -s || at[0] > v.w + s {
            continue;
        }
        let r = (0.12 * s).max(0.6 * v.ppp);
        let body = [at[0], at[1] - 0.66 * s];
        let head = match c.pose {
            0 => [at[0] + 0.22 * s * c.face, at[1] - 1.12 * s],
            1 => [at[0] + 0.35 * s * c.face, at[1] - 0.45 * s],
            _ => [at[0] + 0.04 * s * c.face, at[1] - 0.84 * s],
        };
        p.line(
            [body[0] - 0.2 * s * c.face, body[1]],
            [body[0] + 0.12 * s * c.face, body[1]],
            r + 0.6 * v.ppp,
            0.8,
            INK,
        );
        p.line(
            body,
            head,
            (0.05 * s).max(0.5 * v.ppp) + 0.4 * v.ppp,
            0.8,
            INK,
        );
        p.line(at, body, (0.02 * s).max(0.4 * v.ppp), 0.8, INK);
        p.line(
            [body[0] - 0.2 * s * c.face, body[1]],
            [body[0] + 0.12 * s * c.face, body[1]],
            r,
            0.8,
            GREY,
        );
    }
}
