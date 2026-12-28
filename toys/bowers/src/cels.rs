//! The cels: everything that moves, hand-painted in flat colour inside an ink line, as Gross's studio
//! painted Dot and the Kangaroo's animals on cels to lay over the photographed bush. Each figure is
//! painted the studio's way round: the ink line traced first, then the colours filled inside it from the
//! back of the cel, so a line shows only where a figure meets the plate behind it. A figure is drawn
//! upright for the player it belongs to (its seat's own up), so each player's bird stands the right way up
//! in their own half and stands on its head when it raids the other's.

use crate::game::{At, Bird, Female, Game, Item, Kind, Rosella};
use toy_kit::paint::Painter;
use toy_kit::seats::Seat;

pub type Rgba = [f32; 4];

pub const INK: Rgba = [0.07, 0.05, 0.07, 1.0];
const SHADOW: Rgba = [0.05, 0.04, 0.02, 0.28];
const BODY: Rgba = [0.10, 0.09, 0.21, 1.0];
const SHEEN: Rgba = [0.25, 0.24, 0.52, 1.0];
const IRIS: Rgba = [0.58, 0.58, 1.0, 1.0];
const BILL: Rgba = [0.90, 0.85, 0.56, 1.0];
const LEGS: Rgba = [0.82, 0.76, 0.58, 1.0];
const OLIVE: Rgba = [0.44, 0.50, 0.25, 1.0];
const CREAM: Rgba = [0.90, 0.88, 0.74, 1.0];
const SCALLOP: Rgba = [0.46, 0.42, 0.30, 1.0];
const RUFOUS: Rgba = [0.55, 0.42, 0.22, 1.0];
const STICK: Rgba = [0.64, 0.54, 0.35, 1.0];
const STICK_DARK: Rgba = [0.38, 0.31, 0.20, 1.0];
const STRAW: Rgba = [0.86, 0.79, 0.50, 1.0];
const STRAW_DARK: Rgba = [0.70, 0.60, 0.33, 1.0];
const BLUE: Rgba = [0.17, 0.43, 0.88, 1.0];
const NAVY: Rgba = [0.08, 0.20, 0.52, 1.0];
const PALE_BLUE: Rgba = [0.58, 0.75, 0.99, 1.0];
const BERRY: Rgba = [0.20, 0.24, 0.64, 1.0];
const PETAL: Rgba = [0.42, 0.47, 0.96, 1.0];
const YOLK: Rgba = [0.96, 0.90, 0.58, 1.0];
const LEAF: Rgba = [0.93, 0.73, 0.19, 1.0];
const SHELL: Rgba = [0.93, 0.89, 0.79, 1.0];
const SHELL_LINE: Rgba = [0.58, 0.48, 0.38, 1.0];
const CRIMSON: Rgba = [0.82, 0.11, 0.13, 1.0];
const CHEEK: Rgba = [0.38, 0.58, 0.96, 1.0];

/// One shape of a figure, in its own units (x forward, y up).
#[derive(Clone, Copy)]
enum Sh {
    Disc([f32; 2], f32, Rgba),
    Line([f32; 2], [f32; 2], f32, Rgba),
}

/// Where a figure stands on the screen, and which way is up for it.
#[derive(Clone, Copy)]
pub struct Pen {
    /// its feet (pixels)
    o: [f32; 2],
    right: [f32; 2],
    up: [f32; 2],
    /// pixels a unit
    s: f32,
}

impl Pen {
    /// At a screen point (points), upright for `seat`, `s` pixels a unit; `face` -1 mirrors it.
    pub fn new(at: [f64; 2], seat: &Seat, ppp: f64, s: f64, face: f64) -> Pen {
        let u = seat.edge.up();
        let up = [u[0] as f32, u[1] as f32];
        let f = if face < 0.0 { -1.0 } else { 1.0 };
        Pen {
            o: [(at[0] * ppp) as f32, (at[1] * ppp) as f32],
            right: [-up[1] * f, up[0] * f],
            up,
            s: (s * ppp) as f32,
        }
    }
    fn at(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.o[0] + (self.right[0] * q[0] + self.up[0] * q[1]) * self.s,
            self.o[1] + (self.right[1] * q[0] + self.up[1] * q[1]) * self.s,
        ]
    }
}

/// A figure being painted: its shapes, inked and filled together.
struct Fig {
    shapes: [Sh; 48],
    n: usize,
    /// shapes from here on are painted lines inside the figure, not inked round
    inner: usize,
}

impl Fig {
    fn new() -> Fig {
        Fig {
            shapes: [Sh::Disc([0.0; 2], 0.0, INK); 48],
            n: 0,
            inner: 48,
        }
    }
    fn push(&mut self, s: Sh) {
        if self.n < self.shapes.len() {
            self.shapes[self.n] = s;
            self.n += 1;
        }
    }
    fn disc(&mut self, c: [f32; 2], r: f32, col: Rgba) {
        self.push(Sh::Disc(c, r, col));
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, col: Rgba) {
        self.push(Sh::Line(a, b, r, col));
    }
    /// From here, the painted details inside the line.
    fn details(&mut self) {
        self.inner = self.n;
    }
    /// The ink line traced round, then the colours filled inside it.
    fn paint(&self, p: &mut Painter, pen: &Pen, ink: f32) {
        let edge = 0.9;
        let lw = ink * pen.s.max(1.0);
        for s in &self.shapes[..self.n.min(self.inner)] {
            match *s {
                Sh::Disc(c, r, _) => p.disc(pen.at(c), r * pen.s + lw, edge, INK),
                Sh::Line(a, b, r, _) => p.line(pen.at(a), pen.at(b), r * pen.s + lw, edge, INK),
            }
        }
        for s in &self.shapes[..self.n] {
            match *s {
                Sh::Disc(c, r, col) => p.disc(pen.at(c), r * pen.s, edge, col),
                Sh::Line(a, b, r, col) => p.line(pen.at(a), pen.at(b), r * pen.s, edge, col),
            }
        }
    }
}

/// A painted shadow under a figure: a translucent pool on its own cel.
fn shadow(p: &mut Painter, pen: &Pen, w: f32, lift: f32) {
    let k = 1.0 / (1.0 + lift * 0.04);
    let a = pen.at([-w * 0.5 * k, 0.0]);
    let b = pen.at([w * 0.5 * k, 0.0]);
    let mut c = SHADOW;
    c[3] *= k;
    p.line(a, b, 3.5 * pen.s * k, 2.0 * pen.s, c);
}

/// How a male is posed in this drawing.
#[derive(Clone, Copy)]
pub struct Pose {
    /// 0..1 of a wingbeat
    pub flap: f32,
    /// up off the floor (units)
    pub lift: f32,
    /// a hop's bob (units)
    pub bob: f32,
    /// display: puffed, wings flicking (0..1), and the flick's phase
    pub dance: f32,
    pub flick: f32,
    pub stunned: bool,
}

impl Pose {
    pub fn of(b: &Bird, t: f64) -> Pose {
        let flying = b.speed > 90.0 || b.lunge > 0.0;
        let hopping = b.speed > 8.0 && !flying;
        Pose {
            flap: ((t * 7.5) % 1.0) as f32,
            lift: if flying {
                (10.0 + b.speed.min(700.0) * 0.012) as f32
            } else {
                0.0
            },
            bob: if hopping {
                ((t * 11.0).sin().abs() * 3.0) as f32
            } else {
                0.0
            },
            dance: b.dance.clamp(0.0, 1.0) as f32,
            flick: ((t * 9.0).sin()) as f32,
            stunned: b.stun > 0.0,
        }
    }
}

/// A male satin bowerbird: glossy blue-black, violet eye, pale bill. `holding` is what's in his bill.
pub fn male(p: &mut Painter, pen: &Pen, pose: Pose, holding: Option<Kind>, ink: f32) {
    shadow(p, pen, 26.0, pose.lift);
    let y = pose.lift + pose.bob;
    let puff = 2.2 * pose.dance;
    let mut f = Fig::new();
    let flying = pose.lift > 0.0;
    if !flying {
        f.line([-2.0, y + 8.0], [-3.0, y], 1.3, LEGS);
        f.line([3.0, y + 8.0], [4.0, y], 1.3, LEGS);
    }
    let tail_up = if pose.stunned { 6.0 } else { 0.0 };
    f.line([-7.0, y + 13.0], [-17.0, y + 8.0 + tail_up], 3.8, BODY);
    f.line([-6.0, y + 13.0], [6.0, y + 17.0], 8.0 + puff, BODY);
    let head = if pose.dance > 0.3 {
        [9.0, y + 27.0]
    } else {
        [10.0, y + 25.0]
    };
    f.disc(head, 6.2 + puff * 0.3, BODY);
    f.line(
        [head[0] + 4.0, head[1] - 0.5],
        [head[0] + 10.0, head[1] - 2.5],
        2.1,
        BILL,
    );
    // the wings, folded, or beating in flight
    let (wing_a, wing_b) = if flying {
        let a = (pose.flap * std::f32::consts::TAU).sin();
        ([-1.0, y + 20.0], [-12.0, y + 22.0 + 15.0 * a])
    } else {
        let k = pose.dance * (0.5 + 0.5 * pose.flick);
        ([-3.0, y + 18.0], [-15.0, y + 12.0 + 8.0 * k])
    };
    f.line(wing_a, wing_b, 4.2, BODY);
    f.details();
    f.line(wing_a, wing_b, 2.4, SHEEN);
    f.line([-4.0, y + 17.0], [5.0, y + 20.0], 2.0, SHEEN);
    f.disc([head[0] + 1.5, head[1] + 1.0], 2.3, IRIS);
    f.disc([head[0] + 2.0, head[1] + 1.0], 1.0, INK);
    f.paint(p, pen, ink);
    if let Some(k) = holding {
        let tip = pen.at([head[0] + 11.0, head[1] - 3.0]);
        item_at(p, tip, k, 0.6, pen.s * 0.85);
    }
}

/// The female, a "green bird": olive above, cream scalloped below, blue-eyed.
pub fn female(p: &mut Painter, pen: &Pen, t: f64, flying: bool, ink: f32) {
    let lift = if flying { 14.0 } else { 0.0 };
    shadow(p, pen, 24.0, lift);
    let y = lift;
    let mut f = Fig::new();
    if !flying {
        f.line([-2.0, y + 8.0], [-3.0, y], 1.2, LEGS);
        f.line([3.0, y + 8.0], [4.0, y], 1.2, LEGS);
    }
    f.line([-7.0, y + 13.0], [-19.0, y + 8.0], 3.3, RUFOUS);
    f.line([-5.0, y + 13.0], [6.0, y + 16.0], 7.5, CREAM);
    f.disc([9.5, y + 24.0], 5.8, OLIVE);
    f.line([13.0, y + 23.5], [18.0, y + 22.0], 1.8, SCALLOP);
    let (wa, wb) = if flying {
        let a = ((t * 7.0 % 1.0) as f32 * std::f32::consts::TAU).sin();
        ([0.0, y + 19.0], [-11.0, y + 21.0 + 14.0 * a])
    } else {
        ([-2.0, y + 18.0], [-14.0, y + 12.0])
    };
    f.line(wa, wb, 4.0, RUFOUS);
    f.details();
    f.line([-4.0, y + 19.0], [7.0, y + 20.5], 3.0, OLIVE);
    for k in 0..4 {
        let x = -3.0 + 2.8 * k as f32;
        f.line([x, y + 9.0], [x + 1.6, y + 10.0], 0.7, SCALLOP);
        f.line([x + 1.0, y + 12.5], [x + 2.6, y + 13.5], 0.7, SCALLOP);
    }
    f.disc([11.0, y + 25.0], 2.0, [0.36, 0.46, 0.96, 1.0]);
    f.disc([11.4, y + 25.0], 0.9, INK);
    f.paint(p, pen, ink);
}

/// A crimson rosella crossing overhead, its shadow on the floor far below.
pub fn rosella(p: &mut Painter, r: &Rosella, seat: &Seat, ppp: f64, ink: f32) {
    let ahead = seat.to_local([r.p[0] + r.v[0], r.p[1] + r.v[1]])[0] - seat.to_local(r.p)[0];
    let face = if ahead >= 0.0 { 1.0 } else { -1.0 };
    let pen = Pen::new(r.p, seat, ppp, 1.15, face);
    // its shadow, cast well down the floor (toward the seat's own edge)
    let q = seat.to_local(r.p);
    let sh = Pen::new(
        seat.to_screen([q[0] - 20.0 * face, q[1] - 46.0]),
        seat,
        ppp,
        1.0,
        face,
    );
    shadow(p, &sh, 30.0, 30.0);
    let a = ((r.flap % 1.0) as f32 * std::f32::consts::TAU).sin();
    let mut f = Fig::new();
    f.line([-6.0, 0.0], [-24.0, -3.0], 2.6, NAVY);
    f.line([-6.0, 0.0], [7.0, 2.0], 6.0, CRIMSON);
    f.disc([10.0, 4.0], 4.8, CRIMSON);
    f.line([-1.0, 3.0], [-10.0, 6.0 + 16.0 * a], 3.8, BLUE);
    f.details();
    f.line([-2.0, 3.0], [-8.0, 5.0 + 12.0 * a], 1.6, NAVY);
    f.disc([10.0, 1.8], 2.0, CHEEK);
    f.disc([12.0, 5.0], 1.0, INK);
    f.line([14.0, 4.0], [16.0, 2.5], 1.2, CREAM);
    f.paint(p, &pen, ink);
}

/// One thing on the floor, at `c` (pixels), `s` pixels a unit.
pub fn item_at(p: &mut Painter, c: [f32; 2], kind: Kind, turn: f32, s: f32) {
    let (cs, sn) = (turn.cos(), turn.sin());
    let at = |x: f32, y: f32| [c[0] + (cs * x - sn * y) * s, c[1] + (sn * x + cs * y) * s];
    let ink = 0.9 * s;
    let e = 0.8;
    match kind {
        Kind::Feather => {
            // a rosella's tail feather: broad, tapering to the quill, its tip paler
            let vane = [(-7.0, 1.4), (-2.0, 2.3), (3.0, 2.9), (7.5, 2.6)];
            for &(x, r) in &vane {
                p.disc(at(x, 0.0), r * s + ink, e, INK);
            }
            p.line(at(-11.0, 0.0), at(-7.0, 0.0), 0.6 * s + ink, e, INK);
            for &(x, r) in &vane {
                p.disc(at(x, 0.0), r * s, e, BLUE);
            }
            p.line(at(-7.0, 0.0), at(7.5, 0.0), 1.4 * s, e, BLUE);
            p.disc(at(8.2, 0.0), 1.6 * s, e, PALE_BLUE);
            p.line(at(-11.0, 0.0), at(8.0, 0.0), 0.5 * s, e, NAVY);
        }
        Kind::Cap => {
            p.disc(c, 5.0 * s + ink, e, INK);
            p.disc(c, 5.0 * s, e, BLUE);
            p.ring(c, 3.8 * s, 1.1 * s, e, PALE_BLUE);
        }
        Kind::Berry => {
            for (x, y) in [(-2.2, 0.0), (2.2, 0.6), (0.0, -2.6)] {
                p.disc(at(x, y), 2.6 * s + ink, e, INK);
            }
            for (x, y) in [(-2.2, 0.0), (2.2, 0.6), (0.0, -2.6)] {
                p.disc(at(x, y), 2.6 * s, e, BERRY);
                p.disc(at(x - 0.8, y - 0.8), 0.7 * s, e, PALE_BLUE);
            }
        }
        Kind::Flower => {
            for k in 0..5 {
                let a = k as f32 * 1.2566;
                p.disc(at(3.0 * a.cos(), 3.0 * a.sin()), 2.4 * s + ink, e, INK);
            }
            for k in 0..5 {
                let a = k as f32 * 1.2566;
                p.disc(at(3.0 * a.cos(), 3.0 * a.sin()), 2.4 * s, e, PETAL);
            }
            p.disc(c, 1.4 * s, e, YOLK);
        }
        Kind::Leaf => {
            p.line(at(-6.0, 0.0), at(6.0, 0.0), 3.4 * s + ink, e, INK);
            p.line(at(-6.0, 0.0), at(6.0, 0.0), 3.4 * s, e, LEAF);
            p.line(at(-8.0, 0.0), at(5.0, 0.0), 0.5 * s, e, STICK_DARK);
        }
        Kind::Shell => {
            p.disc(c, 4.4 * s + ink, e, INK);
            p.disc(c, 4.4 * s, e, SHELL);
            p.ring(at(0.6, 0.3), 2.4 * s, 0.6 * s, e, SHELL_LINE);
            p.disc(at(1.0, 0.5), 0.8 * s, e, SHELL_LINE);
        }
    }
}

/// A thing as it lies (or falls), with its painted shadow.
pub fn item(p: &mut Painter, it: &Item, ppp: f64) {
    let s = (ppp * 1.35) as f32;
    let c = [(it.p[0] * ppp) as f32, (it.p[1] * ppp) as f32];
    let lift = match it.at {
        At::Falling(h) => h as f32,
        _ => 0.0,
    };
    let k = 1.0 / (1.0 + lift * 0.05);
    p.disc(
        [c[0] + 1.5 * s, c[1] + 2.0 * s],
        5.0 * s * k,
        2.5 * s,
        [0.0, 0.0, 0.0, 0.22 * k],
    );
    item_at(p, [c[0], c[1] - lift * s], it.kind, it.turn as f32, s);
}

/// A bower: its court of straw (behind, toward the middle), then the avenue's two walls of sticks.
pub fn court(p: &mut Painter, g: &Game, s: usize, ppp: f64) {
    let b = &g.bowers[s];
    let seat = &b.seat;
    let px = |q: [f64; 2]| {
        let v = seat.to_screen(q);
        [(v[0] * ppp) as f32, (v[1] * ppp) as f32]
    };
    let k = ppp as f32;
    // the court: a mat of straw and pale grass stems the male has laid, thick at the middle, ragged
    // at the rim
    let [cx, cy] = b.court;
    let [rx, ry] = b.reach;
    // painted opaque on the cel, inked round a ragged rim of tufts
    let mut r = crate::game::Rng::new(0x5AA ^ s as u64);
    let rim: Vec<([f32; 2], f32)> = (0..40)
        .map(|n| {
            let a = n as f64 / 40.0 * std::f64::consts::TAU;
            let w = 1.0 + 0.06 * r.signed();
            let c = [cx + a.cos() * rx * 0.9 * w, cy + a.sin() * ry * 0.82 * w];
            (px(c), ((ry * 0.28) * (0.8 + 0.4 * r.unit())) as f32 * k)
        })
        .collect();
    let body = (ry * 0.84) as f32 * k;
    let (l, rr) = (px([cx - rx + ry, cy]), px([cx + rx - ry, cy]));
    p.line(l, rr, body + 1.0 * k, 0.8, INK);
    for &(c, w) in &rim {
        p.disc(c, w + 1.0 * k, 0.8, INK);
    }
    let base = [0.74, 0.64, 0.39, 1.0];
    p.line(l, rr, body, 0.8, base);
    for &(c, w) in &rim {
        p.disc(c, w, 0.8, base);
    }
    let mut r = crate::game::Rng::new(0x57A ^ s as u64);
    for n in 0..230 {
        let u = r.signed();
        let v = r.signed() * (1.0 - u * u).sqrt();
        let c = [cx + u * rx * 1.02, cy + v * ry * 1.0];
        let a = 0.5 * r.signed();
        let l = 3.0 + 5.0 * r.unit();
        let d = [a.cos() * l, a.sin() * l * 0.6];
        let col = match n % 4 {
            0 => STRAW_DARK,
            1 => [0.93, 0.87, 0.62, 1.0],
            _ => STRAW,
        };
        p.line(
            px([c[0] - d[0], c[1] - d[1]]),
            px([c[0] + d[0], c[1] + d[1]]),
            0.8 * k,
            0.7,
            col,
        );
    }
}

/// The avenue's two walls, seen from its end as the player looks along it to the court: sticks pushed into
/// the floor in two parallel rows, curving in toward each other, the dark avenue between them; the far end
/// of each wall in its own shade behind the near, the inner faces painted.
pub fn walls(p: &mut Painter, g: &Game, s: usize, ppp: f64, ink: f32) {
    let b = &g.bowers[s];
    let seat = &b.seat;
    let px = |q: [f64; 2]| {
        let v = seat.to_screen(q);
        [(v[0] * ppp) as f32, (v[1] * ppp) as f32]
    };
    let k = ppp as f32;
    let [bx, by] = b.bower;
    let mut r = crate::game::Rng::new(0xB0 ^ s as u64);
    p.line(
        px([bx - 26.0, by - 3.0]),
        px([bx + 26.0, by - 3.0]),
        10.0 * k,
        7.0 * k,
        SHADOW,
    );
    // the avenue seen down its length: dark, the court's straw showing at its far mouth
    p.line(
        px([bx, by]),
        px([bx, by + 34.0]),
        6.0 * k,
        3.0 * k,
        [0.13, 0.10, 0.07, 0.9],
    );
    p.disc(
        px([bx, by + 30.0]),
        3.5 * k,
        2.0 * k,
        [0.80, 0.70, 0.44, 0.8],
    );
    // far rows first, standing higher (further) and in shade
    for row in (0..4).rev() {
        let d = row as f64 / 3.0;
        let lift = 9.0 * d;
        let shade = 1.0 - 0.32 * d as f32;
        for side in [-1.0, 1.0] {
            for n in 0..10 {
                let u = n as f64 / 9.0;
                // a wall is a band of sticks from the avenue's edge outward
                let x0 = bx + side * (8.0 + 17.0 * u + 1.5 * r.signed()) * (1.0 - 0.1 * d);
                let tall = (64.0 - 20.0 * u + 7.0 * r.signed()) * (1.0 - 0.12 * d);
                let bend = -side * (6.0 + 5.0 * (1.0 - u) + 2.0 * r.signed());
                let a = px([x0, by + lift]);
                let m = px([x0 + bend * 0.35, by + lift + tall * 0.55]);
                let top = px([x0 + bend, by + lift + tall]);
                let c = match (n + row) % 4 {
                    1 => STICK_DARK,
                    3 => [0.74, 0.64, 0.44, 1.0],
                    _ => STICK,
                };
                let col = [c[0] * shade, c[1] * shade, c[2] * shade, 1.0];
                let wide = (1.0 + 0.6 * r.unit()) as f32 * k;
                p.line(a, m, wide + ink * k, 0.8, INK);
                p.line(m, top, wide * 0.85 + ink * k, 0.8, INK);
                p.line(a, m, wide, 0.8, col);
                p.line(m, top, wide * 0.85, 0.8, col);
                if u < 0.3 {
                    // the inner face, painted with chewed matter and saliva
                    p.line(a, m, wide * 0.6, 0.8, [0.27, 0.21, 0.16, 0.8]);
                }
            }
        }
    }
}

/// Each player's score along their edge: a green bird's feather for each round she chose them.
pub fn tallies(p: &mut Painter, g: &Game, scores: &[u32], first_to: u32, ppp: f64) {
    let k = ppp as f32;
    for s in 0..2 {
        let seat = g.bowers[s].seat;
        let score = scores.get(s).copied().unwrap_or(0);
        for m in toy_kit::rounds::tally(&seat, score, first_to, 30.0, 40.0) {
            let pen = Pen::new(m.at, &seat, ppp, 1.7, 1.0);
            let vane = [(-5.0, 1.5), (-1.0, 2.6), (3.0, 3.0), (6.5, 2.4)];
            if m.won {
                for &(x, r) in &vane {
                    p.disc(pen.at([x, 0.3 * x]), r * pen.s + 0.9 * k, 0.8, INK);
                }
                for &(x, r) in &vane {
                    p.disc(pen.at([x, 0.3 * x]), r * pen.s, 0.8, OLIVE);
                }
                p.line(
                    pen.at([-9.0, -2.7]),
                    pen.at([7.0, 2.1]),
                    0.5 * k,
                    0.6,
                    SCALLOP,
                );
            } else {
                for &(x, r) in &vane {
                    p.disc(pen.at([x, 0.3 * x]), r * pen.s, 0.8, [0.9, 0.84, 0.6, 0.4]);
                }
            }
        }
    }
}

/// The count-in: three blue berries at the middle, one taken away each beat.
pub fn count_in(p: &mut Painter, size: [f64; 2], left: u32, ppp: f64) {
    let s = (ppp * 1.5) as f32;
    let c = [size[0] * 0.5, size[1] * 0.5];
    for k in 0..left.min(3) {
        let x = (k as f64 - 1.0) * 26.0;
        let q = [((c[0] + x) * ppp) as f32, (c[1] * ppp) as f32];
        item_at(p, q, Kind::Berry, 0.3 * k as f32, s);
    }
}

/// The female at her place: flying while far from where she's going.
pub fn female_at(p: &mut Painter, f: &Female, g: &Game, t: f64, ppp: f64, ink: f32) {
    // she's upright for whoever's half she is in
    let s = usize::from(g.bowers[1].seat.contains(f.p));
    let seat = g.bowers[s].seat;
    let d = (f.to[0] - f.p[0]).hypot(f.to[1] - f.p[1]);
    let face = f.face * if s == 1 { -1.0 } else { 1.0 };
    let pen = Pen::new(f.p, &seat, ppp, 1.4, face);
    female(p, &pen, t, d > 12.0, ink);
}
