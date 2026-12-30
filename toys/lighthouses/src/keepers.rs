//! The keepers, cut as Laguionie cut his figures: a few pieces of painted paper, a smock, trousers, a
//! head and a cap, one arm jointed at the shoulder. A person keeping a light stands on its gallery beside
//! the lantern: La Vieille's keeper in a rust smock, Ar-Men's in blue, the same on both phones. A keeper
//! arriving climbs up through the gallery and waves; one leaving waves and goes down; winding, the arm
//! turns the crank; sounding, it reaches up to the horn's cord. A light that keeps itself has no one on
//! its gallery.
//!
//! Down the tower runs the slit where the clockwork's weight hangs, lit from inside: high when wound,
//! sinking as the lens turns, flushing red when nearly run down (every tower's, a friend's too).

use crate::cut::{ellipse, mix, Kind, Look, Stand};
use crate::scene::Shot;
use crate::sea::Keep;

/// A keeper climbing up or down, and waving (seconds).
const CLIMB: f32 = 1.1;
const WAVE: f32 = 1.8;

/// The smock of whoever keeps light `i` (and the colour of its horn's strips): La Vieille's keeper wears
/// rust and Ar-Men's blue, on both phones, whoever is holding which phone.
pub fn coat(k: Keep, i: usize) -> [f32; 3] {
    match k {
        Keep::Itself => [0.78, 0.8, 0.84],
        _ if i == crate::sea::AR_MEN => [0.3, 0.47, 0.8],
        _ => [0.8, 0.36, 0.2],
    }
}

/// What a keeper on the gallery is doing.
#[derive(Clone, Copy, PartialEq)]
enum Doing {
    Standing,
    Waving,
    Winding,
    Sounding,
}

/// Where a tower's gallery is, for the figure and the horn (px).
pub struct Gallery {
    pub cx: f32,
    /// The gallery's walk (the figure's feet), the lantern's half width, the gallery's half width.
    pub walk: f32,
    pub lw: f32,
    pub gw: f32,
    /// Pixels an eye-height at the tower.
    pub u: f32,
}

impl Shot<'_> {
    /// Who is on light `i`'s gallery, how far up they have climbed (0 below, 1 standing), and what they
    /// are doing.
    fn on_gallery(&self, i: usize) -> Option<(Keep, f32, Doing)> {
        let l = &self.w.lights[i];
        let since = self.view.since[i];
        let who = match l.kept {
            Keep::Me | Keep::Friend => l.kept,
            Keep::Itself => {
                // gone: wave, then go down
                let was = self.view.was[i];
                if was == Keep::Itself || since > WAVE + CLIMB {
                    return None;
                }
                let up = 1.0 - ((since - WAVE) / CLIMB).clamp(0.0, 1.0);
                let doing = if since < WAVE {
                    Doing::Waving
                } else {
                    Doing::Standing
                };
                return Some((was, up, doing));
            }
        };
        let up = (since / CLIMB).clamp(0.0, 1.0);
        let sounding = self.w.rings.iter().any(|r| r.light == i && r.age < 1.0);
        let doing = if (CLIMB..CLIMB + WAVE).contains(&since) {
            Doing::Waving
        } else if l.winding {
            Doing::Winding
        } else if sounding {
            Doing::Sounding
        } else {
            Doing::Standing
        };
        Some((who, up, doing))
    }

    /// The keeper on light `i`'s gallery, if anyone is there.
    pub fn figure(&self, st: &mut Stand, i: usize, g: &Gallery) {
        let Some((who, up, doing)) = self.on_gallery(i) else {
            return;
        };
        if up <= 0.0 {
            return;
        }
        let p = &self.p;
        let h = g.u * 0.15;
        let side = -Self::horn_side(i);
        let x = g.cx + side * (g.lw + h * 0.16);
        let y = g.walk + (1.0 - up) * h * 1.05;
        let lit = 0.72 + 0.28 * p.day;
        let shade = |c: [f32; 3]| [c[0] * lit, c[1] * lit, c[2] * lit];
        let smock = shade(coat(who, i));
        let dark = shade([0.12, 0.12, 0.15]);
        let skin = shade([0.86, 0.7, 0.56]);
        let cut = |pts: &[[f32; 2]]| clip_above(pts, g.walk);
        let seed = 290.0 + 4.0 * i as f32;
        let legs = cut(&[
            [x - 0.12 * h, y],
            [x - 0.09 * h, y - 0.44 * h],
            [x + 0.09 * h, y - 0.44 * h],
            [x + 0.12 * h, y],
        ]);
        st.flat(&legs, [x, y], Look::paper(dark, seed));
        let body = cut(&[
            [x - 0.18 * h, y - 0.38 * h],
            [x - 0.12 * h, y - 0.8 * h],
            [x + 0.12 * h, y - 0.8 * h],
            [x + 0.18 * h, y - 0.38 * h],
        ]);
        st.piece(&body, [x, y], Look::paper(smock, seed + 1.0));
        let head = cut(&ellipse([x, y - 0.91 * h], [0.1 * h, 0.11 * h], 10, 0.0));
        st.flat(&head, [x, y], Look::paper(skin, seed + 2.0));
        let cap = cut(&ellipse(
            [x - side * 0.02 * h, y - 1.0 * h],
            [0.14 * h, 0.045 * h],
            10,
            0.0,
        ));
        st.flat(&cap, [x, y], Look::paper(dark, seed + 3.0));
        // the arm, from the shoulder: down, waving, turning the crank, or up to the cord
        let t = self.clock();
        let a = match doing {
            Doing::Standing => 0.12 * (t * 0.9 + i as f32).sin(),
            Doing::Waving => 2.6 + 0.45 * (t * 7.0).sin(),
            Doing::Winding => 1.2 + 0.7 * (t * 6.0).sin(),
            Doing::Sounding => 2.3,
        };
        let face = if doing == Doing::Waving { side } else { -side };
        let sh = [x + face * 0.11 * h, y - 0.76 * h];
        let (len, wide) = (0.4 * h, 0.055 * h);
        let (sn, cs) = (a * face).sin_cos();
        let put = |u: f32, v: f32| [sh[0] + u * cs + v * sn, sh[1] - u * sn + v * cs];
        let arm = cut(&[
            put(-wide, 0.0),
            put(-wide, len),
            put(wide, len),
            put(wide, 0.0),
        ]);
        st.flat(&arm, sh, Look::paper(smock, seed + 3.5));
    }

    /// The keeper's window (lit while a person keeps the light) and the slit where the clockwork's weight
    /// hangs, on the tower's face between `top_y` and `foot`.
    pub fn clockwork(&self, st: &mut Stand, i: usize, foot: [f32; 2], top_y: f32, wt: f32, u: f32) {
        let l = &self.w.lights[i];
        let p = &self.p;
        let height = foot[1] - top_y;
        let kept = l.kept != Keep::Itself || self.view.mine == Some(i);
        let wy = top_y + height * 0.2;
        let (ww, wh) = (wt * 0.34, u * 0.05);
        let pane = if kept {
            mix([0.95, 0.66, 0.3], [0.9, 0.85, 0.7], p.day)
        } else {
            p.lit([0.07, 0.07, 0.09])
        };
        let win = [
            [foot[0] + ww * 0.2, wy + wh],
            [foot[0] + ww * 0.2, wy],
            [foot[0] + ww * 1.6, wy],
            [foot[0] + ww * 1.6, wy + wh],
        ];
        st.flat(&win, foot, Look::paper(pane, 250.0 + i as f32));
        if kept {
            let c = [foot[0] + ww * 0.9, wy + wh * 0.5];
            let r = u * 0.08;
            st.fan(
                c,
                &ellipse(c, [r, r], 12, 0.0),
                Look::of(Kind::Glow, [1.0, 0.7, 0.35], 0.3 * (1.0 - p.day), 3.0),
            );
        }
        // the slit, lit from inside, and the weight on its chain
        let (sx, sw) = (foot[0] - wt * 0.35, (wt * 0.2).max(self.at.pt(2.0)));
        let (s0, s1) = (top_y + height * 0.3, top_y + height * 0.9);
        let low = l.wound < 0.2;
        let blink = low && (self.drawing / 4) % 2 == 0;
        let inside = if blink {
            [0.88, 0.3, 0.2]
        } else if l.winding {
            [1.0, 0.86, 0.55]
        } else {
            mix(
                p.lit([0.55, 0.42, 0.28]),
                [0.86, 0.72, 0.5],
                0.6 * (1.0 - p.day),
            )
        };
        let slit = [[sx - sw, s1], [sx - sw, s0], [sx + sw, s0], [sx + sw, s1]];
        st.flat(&slit, foot, Look::paper(inside, 260.0 + i as f32));
        let wy = s1 - (s1 - s0) * l.wound.clamp(0.0, 1.0) * 0.86;
        let lead = [0.09, 0.09, 0.11];
        let chain = (sw * 0.18).max(self.at.pt(0.6));
        let wh = (s1 - s0) * 0.14;
        let line = [
            [sx - chain, wy - wh],
            [sx - chain, s0],
            [sx + chain, s0],
            [sx + chain, wy - wh],
        ];
        st.flat(&line, foot, Look::paper(lead, 262.0));
        let weight = [
            [sx - sw * 0.8, wy],
            [sx - sw * 0.8, wy - wh],
            [sx + sw * 0.8, wy - wh],
            [sx + sw * 0.8, wy],
        ];
        st.flat(&weight, foot, Look::paper(lead, 261.0));
    }
}

/// The part of a piece above `y` (px; smaller is higher): a figure climbing through the gallery's hatch.
pub fn clip_above(pts: &[[f32; 2]], y: f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(pts.len() + 2);
    let n = pts.len();
    for k in 0..n {
        let (a, b) = (pts[k], pts[(k + 1) % n]);
        let (ia, ib) = (a[1] <= y, b[1] <= y);
        if ia {
            out.push(a);
        }
        if ia != ib {
            let f = (y - a[1]) / (b[1] - a[1]);
            out.push([a[0] + (b[0] - a[0]) * f, y]);
        }
    }
    out
}
