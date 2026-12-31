//! What stands in front of the camera at one moment: the mud's pellets, burrows and footprints, the crabs
//! and their shadows under a low sun, and each seat's tally of visits pressed into the mud at its edge, as a
//! list of soft shapes in pixels (`toy_kit::paint::Shape`). The camera photographs one of these through each
//! of its three filters, each taken at its own moment (`separation.rs`).

#[path = "crab.rs"]
mod crab;
#[path = "tally.rs"]
mod tally;

use crate::beach::Beach;
use crate::game::Seats;
use crab::ClawPaint;
use toy_kit::paint::{pm, Shape};

/// Each seat's colour, as the print gives its pure separations: red, cyan, magenta, green, a paper white
/// and blue, so that neighbours round the table are never alike (the seats go round in order).
const SEAT_COLOURS: [[f32; 3]; 6] = [
    [0.93, 0.2, 0.14],
    [0.18, 0.86, 0.92],
    [0.95, 0.24, 0.78],
    [0.36, 0.9, 0.22],
    [0.97, 0.95, 0.9],
    [0.3, 0.46, 1.0],
];

/// Seat `i`'s colour.
pub fn seat_colour(i: usize) -> [f32; 3] {
    SEAT_COLOURS[i % SEAT_COLOURS.len()]
}

/// Where the camera looks: the point at the middle of the screen (points) and how close it has come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub c: [f32; 2],
    pub z: f32,
}

impl Default for View {
    fn default() -> View {
        View {
            c: [0.0; 2],
            z: 1.0,
        }
    }
}

/// One moment of the scene.
#[derive(Default)]
pub struct Picture {
    /// The scene's shapes, the first `scene` of them the flat's (the camera's view frames them when they are
    /// printed), the rest the visits pressed in at the edges, which stay where they are on the screen.
    pub over: Vec<Shape>,
    pub add: Vec<Shape>,
    pub scene: usize,
    /// Where the crabs begin in `over` (the mud's marks come before).
    pub ground: usize,
    /// Shapes the printer takes from the latest drawing alone into all three strips, so they print solidly
    /// in their own colour: the hush's rings, drawn over the mud and under the crabs (the flat's, framed).
    pub steady: Vec<Shape>,
    /// Light added over all, from the latest drawing too: the closed ring's edge, as the separation fringes it.
    pub glow: Vec<Shape>,
    /// The water's level over the mud (0 out .. 1 covered), and the scene's clock.
    pub tide: f32,
    pub time: f32,
    /// A carapace width (points) and the mud's seed, for the mud's own drawing.
    pub unit: f32,
    pub seed: f32,
    pub view: View,
}

/// Each seat's visits this low tide, pressed into the mud at its edge, and the round's end.
pub struct Tally<'a> {
    pub seats: &'a Seats,
    pub visits: &'a [u32],
    /// Which seats a finger plays.
    pub human: &'a [bool],
    /// How far in from each seat's edge its rosettes may reach before its crab (points).
    pub reach: &'a [f32],
    /// 0 hidden .. 1 shown.
    pub shown: f32,
    /// The round's winner, while its moment lasts, and how long since the round ended.
    pub winner: Option<usize>,
    pub since_end: Option<f32>,
}

/// The low sun's shadows fall this way (screen, normalised).
pub(crate) const SUN: [f32; 2] = [0.82, 0.57];

const MUD_DARK: [f32; 3] = [0.17, 0.145, 0.12];

fn rgba(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a.clamp(0.0, 1.0)]
}

fn hash(x: f32) -> f32 {
    ((x * 12.9898).sin() * 43_758.547).fract().abs()
}

impl Picture {
    fn disc(&mut self, c: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        self.line(c, c, r, soft, color);
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, color: [f32; 4]) {
        if color[3] <= 0.002 {
            return;
        }
        self.over.push(Shape {
            a,
            b,
            r,
            ring: 0.0,
            soft,
            _pad: 0.0,
            color: pm(color),
        });
    }
    fn ring(&mut self, c: [f32; 2], r: f32, width: f32, soft: f32, color: [f32; 4]) {
        if color[3] <= 0.002 {
            return;
        }
        self.over.push(Shape {
            a: c,
            b: c,
            r,
            ring: width.max(0.01),
            soft,
            _pad: 0.0,
            color: pm(color),
        });
    }
    /// The scene as it is now, at `ppp` pixels a point.
    pub fn take(&mut self, beach: &Beach, tally: &Tally, ppp: f32, tide: f32, view: View) {
        self.over.clear();
        self.add.clear();
        self.steady.clear();
        self.glow.clear();
        self.tide = tide;
        self.time = beach.t;
        self.unit = beach.u;
        self.seed = 0.37;
        self.view = view;
        self.ground(beach, ppp, tide);
        self.ground = self.over.len();
        self.crabs(beach, ppp);
        // then the visits pressed in at each edge, which stay where they are on the screen
        self.scene = self.over.len();
        self.tally(tally, beach.u, ppp, beach.size);
    }

    /// The mud's own marks: the feeding pellets, the footprints, the mangrove roots, the burrows.
    fn ground(&mut self, beach: &Beach, ppp: f32, tide: f32) {
        let u = beach.u * ppp;
        let px = |p: [f32; 2]| [p[0] * ppp, p[1] * ppp];
        let dry = (1.0 - tide * 1.6).clamp(0.0, 1.0);
        // the feeding pellets, each with its little shadow
        for &(p, r) in &beach.pellets {
            let c = px(p);
            let r = r * ppp;
            self.disc(
                [c[0] + SUN[0] * r * 0.7, c[1] + SUN[1] * r * 0.7],
                r,
                r * 0.5,
                rgba(MUD_DARK, 0.3 * dry),
            );
            self.disc(c, r, r * 0.4, rgba([0.5, 0.46, 0.39], 0.85 * dry));
            self.disc(
                [c[0] - SUN[0] * r * 0.3, c[1] - SUN[1] * r * 0.3],
                r * 0.45,
                r * 0.4,
                rgba([0.62, 0.58, 0.5], 0.5 * dry),
            );
        }
        // footprints, fading as they dry and drowned by the tide
        for pr in &beach.prints {
            let age = beach.t - pr.t;
            let a = (1.0 - age / 20.0).clamp(0.0, 1.0) * 0.32 * dry;
            let c = px(pr.at);
            let d = [pr.turn.cos() * 0.05 * u, pr.turn.sin() * 0.05 * u];
            // only a female walking to a seat's male now leaves her trail in its colour, fading behind her, so
            // the table sees whom she is choosing; the rest is mud
            let now = pr
                .seat
                .filter(|&s| beach.walking_to(pr.who as usize) == Some(s as usize));
            let fresh = (1.0 - age / 5.0).clamp(0.0, 1.0);
            let (colour, r, a) = match now {
                Some(s) if fresh > 0.0 => (seat_colour(s as usize), 0.06 * u, 0.8 * fresh * dry),
                // a female hurrying off from a crab waved out of step digs her feet in
                _ if pr.scuff => (
                    [0.08, 0.065, 0.05],
                    0.075 * u,
                    0.7 * (1.0 - age / 8.0).clamp(0.0, 1.0) * dry,
                ),
                _ => (MUD_DARK, 0.035 * u, a),
            };
            self.line(
                [c[0] - d[0], c[1] - d[1]],
                [c[0] + d[0], c[1] + d[1]],
                r,
                0.02 * u,
                rgba(colour, a),
            );
        }
        // mangrove roots, each with its long shadow
        for &(p, r) in &beach.roots {
            let c = px(p);
            let r = r * ppp;
            let tip = [c[0] + SUN[0] * r * 9.0, c[1] + SUN[1] * r * 9.0];
            self.line(c, tip, r * 0.4, r * 0.5, rgba(MUD_DARK, 0.2 * dry));
            self.disc(c, r * 0.7, r * 0.4, rgba([0.3, 0.26, 0.21], 0.8));
            self.disc(c, r * 0.35, r * 0.25, rgba([0.4, 0.35, 0.29], 1.0));
        }
        for m in &beach.males {
            let b = px(m.burrow(beach.u));
            // the mouth: a lip of worked mud, then dark going down
            self.ring(
                b,
                0.3 * u,
                0.14 * u,
                0.07 * u,
                rgba([0.46, 0.41, 0.34], 0.5 * dry),
            );
            self.disc(b, 0.24 * u, 0.08 * u, rgba([0.16, 0.13, 0.1], 0.9));
            self.disc(
                [b[0] - SUN[0] * 0.05 * u, b[1] - SUN[1] * 0.05 * u],
                0.16 * u,
                0.06 * u,
                rgba([0.05, 0.04, 0.035], 0.95),
            );
            self.disc(b, 0.28 * u, 0.05 * u, rgba([0.36, 0.31, 0.26], m.plug));
        }
    }

    /// The females, then the beach's own males, then each seat's, painted in its colour, on top.
    fn crabs(&mut self, beach: &Beach, ppp: f32) {
        let u = beach.u * ppp;
        let px = |p: [f32; 2]| [p[0] * ppp, p[1] * ppp];
        let claw = if beach.on[2] {
            ClawPaint::yellow()
        } else {
            ClawPaint::grey()
        };
        for (i, f) in beach.females.iter().enumerate() {
            if f.down < 0.98 {
                self.female(f, px(f.pos), u, beach.t, 7.3 + i as f32 * 3.7);
            }
        }
        // the beach's own males, then each seat's, painted in its colour, on top
        for seats in [false, true] {
            for m in beach.males.iter().filter(|m| m.seat.is_some() == seats) {
                if m.down >= 0.98 {
                    continue;
                }
                let at = px(m.at(beach.u));
                let paint = m.seat.map(seat_colour);
                if let Some(c) = paint.filter(|_| m.poke > 0.0) {
                    // his player's touch: a ring of his colour spreading on the wet mud, printed from the
                    // latest drawing into every strip, so the touch is answered in its colour at once
                    let k = 1.0 - m.poke;
                    let w = u * m.scale;
                    let n = self.over.len();
                    self.ring(
                        at,
                        (0.8 + 0.8 * k) * w,
                        (0.06 + 0.08 * m.poke) * w,
                        0.05 * w,
                        rgba(c, 0.8 * m.poke),
                    );
                    self.steady.extend(self.over.drain(n..));
                }
                if let Some(c) = paint {
                    self.hush(beach, m, at, u * m.scale, c);
                }
                self.male(m, at, u * m.scale, beach.t, claw, paint);
            }
        }
    }
}

impl Picture {
    /// The hush, round a seat's male: after each burst a ring of his colour closes in on him as the quiet
    /// goes on, and once it is over the ring sits on him, bright, until someone waves. Wave then and the
    /// females come to him; wave before and they turn away.
    fn hush(&mut self, beach: &Beach, m: &crate::beach::Male, at: [f32; 2], w: f32, c: [f32; 3]) {
        if !beach.on[0] || m.hiding || m.down > 0.05 || beach.chosen.is_some() {
            return;
        }
        let k = (beach.hush() / crate::beach::QUIET).clamp(0.0, 1.0);
        // the ring is printed from one drawing into all three strips, so it is only ever its seat's colour;
        // closed, its three records sit a hair apart, as each strip sits in the printer's gate, so only its
        // edge fringes, and only in its own colour's parts
        let n = self.over.len();
        if k < 1.0 {
            let r = (3.0 - 1.9 * k) * w;
            self.ring(at, r, 0.06 * w, 0.06 * w, rgba(c, 0.65 * k));
            self.steady.extend(self.over.drain(n..));
            return;
        }
        let pulse = 0.5 + 0.5 * (beach.hush() * 9.0).sin();
        self.ring(
            at,
            1.1 * w,
            0.13 * w,
            0.05 * w,
            rgba(c, 0.72 + 0.25 * pulse),
        );
        let glow = (0.17 + 0.05 * pulse) * w;
        self.ring(at, 1.1 * w, glow, 0.06 * w, rgba(c, 0.25));
        self.steady.extend(self.over.drain(n..));
        let apart = (0.035 + 0.02 * pulse) * w;
        for (ch, ang) in [0.3f32, 2.4, 4.5].iter().enumerate() {
            let mut one = [0.0; 3];
            one[ch] = c[ch] * 0.32;
            self.glow.push(Shape {
                a: [at[0] + ang.cos() * apart, at[1] + ang.sin() * apart],
                b: [at[0] + ang.cos() * apart, at[1] + ang.sin() * apart],
                r: 1.1 * w,
                ring: 0.13 * w,
                soft: 0.03 * w,
                _pad: 0.0,
                color: pm(rgba(one, 1.0)),
            });
        }
    }
}

/// The flat's shapes as the printer frames them, enlarging on `view` (pixels; the screen `size`): the same for
/// all three negatives, as an optical printer's blow-up is, so the close-up never tears the colours apart.
pub fn framed(shapes: &[Shape], view: View, size: [f32; 2], ppp: f32, out: &mut Vec<Shape>) {
    let c = [view.c[0] * ppp, view.c[1] * ppp];
    let mid = [size[0] * 0.5, size[1] * 0.5];
    let z = view.z;
    let at = |p: [f32; 2]| [(p[0] - c[0]) * z + mid[0], (p[1] - c[1]) * z + mid[1]];
    out.extend(shapes.iter().map(|sh| Shape {
        a: at(sh.a),
        b: at(sh.b),
        r: sh.r * z,
        ring: sh.ring * z,
        soft: sh.soft * z,
        ..*sh
    }));
}
