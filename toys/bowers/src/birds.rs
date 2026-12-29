//! The birds' cels: the two males, the female and the rosellas, each built as an animator builds a
//! character, from one model drawn the same way every time (`Plumage` is its colour model), and posed for
//! each drawing. A flying bird is a cycle of four key drawings (wings up, passing down, down, passing up),
//! shot on twos, as a wing was animated, not a wing swung smoothly. The male's colours are the field
//! guide's: "glossy blue-black plumage, a pale bluish-white bill and a violet-blue iris" (BirdLife); his
//! gloss is painted as cel painters painted a sheen, a lighter blue on the back and crown with a catch of
//! light along it. Each male wears his player's colour as leg bands, as a banded bird does.

use crate::cels::{item_at, shadow, Fig, Pen, Rgba};
use crate::game::{Bird, Female, Game, Kind, Rosella};
use toy_kit::paint::Painter;
use toy_kit::seats::Seat;

/// A bird's colour model: every colour its cel is painted in.
pub struct Plumage {
    line: Rgba,
    body: Rgba,
    /// the shadow tone under the body
    under: Rgba,
    /// the gloss on the back and crown (the female's olive back), how much smaller than the body it is
    /// painted and how far up it, and its catch of light
    sheen: Rgba,
    sheen_in: f32,
    sheen_up: f32,
    catch: Rgba,
    wing: Rgba,
    wing_tone: Rgba,
    tail: Rgba,
    bill: Rgba,
    eye: Rgba,
    legs: Rgba,
    /// the female's scalloping below
    scallop: Option<Rgba>,
}

pub const MALE: Plumage = Plumage {
    line: [0.05, 0.07, 0.22, 1.0],
    body: [0.09, 0.09, 0.24, 1.0],
    under: [0.04, 0.04, 0.12, 1.0],
    sheen: [0.20, 0.30, 0.68, 1.0],
    sheen_in: 3.0,
    sheen_up: 2.8,
    catch: [0.62, 0.76, 1.0, 1.0],
    wing: [0.07, 0.08, 0.21, 1.0],
    wing_tone: [0.20, 0.30, 0.66, 1.0],
    tail: [0.07, 0.07, 0.19, 1.0],
    bill: [0.90, 0.92, 0.84, 1.0],
    eye: [0.66, 0.52, 0.98, 1.0],
    legs: [0.82, 0.76, 0.60, 1.0],
    scallop: None,
};

pub const FEMALE: Plumage = Plumage {
    line: [0.36, 0.34, 0.16, 1.0],
    body: [0.91, 0.89, 0.74, 1.0],
    under: [0.72, 0.70, 0.52, 1.0],
    sheen: [0.42, 0.48, 0.21, 1.0],
    sheen_in: 1.4,
    sheen_up: 3.4,
    catch: [0.72, 0.76, 0.46, 1.0],
    wing: [0.52, 0.42, 0.18, 1.0],
    wing_tone: [0.64, 0.54, 0.26, 1.0],
    tail: [0.46, 0.40, 0.18, 1.0],
    bill: [0.30, 0.27, 0.18, 1.0],
    eye: [0.36, 0.48, 0.98, 1.0],
    legs: [0.72, 0.66, 0.50, 1.0],
    scallop: Some([0.42, 0.38, 0.24, 1.0]),
};

const CRIMSON: Rgba = [0.82, 0.11, 0.13, 1.0];
const CRIMSON_LINE: Rgba = [0.44, 0.05, 0.07, 1.0];
const CHEEK: Rgba = [0.38, 0.62, 1.0, 1.0];
const ROSELLA_BLUE: Rgba = [0.17, 0.43, 0.88, 1.0];
const NAVY: Rgba = [0.08, 0.20, 0.52, 1.0];

/// How a bird is posed in this drawing.
#[derive(Clone, Copy)]
pub struct Pose {
    /// which of the flight cycle's four key drawings (0 up, 1 passing down, 2 down, 3 passing up)
    pub key: u32,
    pub flying: bool,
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
    /// `drawing` is the drawing's number (twelve a second).
    pub fn of(b: &Bird, t: f64, drawing: u32) -> Pose {
        let flying = b.speed > 90.0 || b.lunge > 0.0;
        let hopping = b.speed > 8.0 && !flying;
        Pose {
            key: drawing % 4,
            flying,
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
    fn resting(drawing: u32, flying: bool) -> Pose {
        Pose {
            key: drawing % 4,
            flying,
            lift: if flying { 14.0 } else { 0.0 },
            bob: 0.0,
            dance: 0.0,
            flick: 0.0,
            stunned: false,
        }
    }
}

/// The wing of one key drawing: shoulder, wrist, and the four primaries' tips (units, before the lift).
fn wing_key(key: u32) -> ([f32; 2], [[f32; 2]; 4]) {
    match key {
        0 => (
            [-3.0, 34.0],
            [[-14.0, 42.0], [-10.5, 44.5], [-6.5, 45.0], [-2.5, 43.0]],
        ),
        1 => (
            [-7.0, 23.0],
            [[-22.0, 25.5], [-21.0, 22.0], [-19.0, 19.0], [-16.0, 17.0]],
        ),
        2 => (
            [-3.0, 8.0],
            [[-11.0, -1.0], [-7.0, -3.0], [-3.0, -3.0], [0.5, -1.0]],
        ),
        _ => (
            [-6.0, 27.0],
            [[-18.0, 32.0], [-19.5, 28.5], [-19.0, 25.0], [-17.0, 22.0]],
        ),
    }
}

fn up(q: [f32; 2], y: f32) -> [f32; 2] {
    [q[0], q[1] + y]
}

/// A wing spread in flight, as its own cel shape (so its line shows over the body): the arm, the four
/// primaries fanned from the wrist, the secondaries filling the trailing edge back to the body.
fn spread_wing(p: &mut Painter, pen: &Pen, pl: &Plumage, key: u32, y: f32, far: bool) {
    let (wrist, tips) = wing_key(key);
    let shoulder = [1.0, 19.0];
    let dim = |c: Rgba| {
        if far {
            [c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, 1.0]
        } else {
            c
        }
    };
    let nudge = if far { [3.0, 1.5] } else { [0.0, 0.0] };
    let at = |q: [f32; 2]| up([q[0] + nudge[0], q[1] + nudge[1]], y);
    let lerp =
        |a: [f32; 2], b: [f32; 2], u: f32| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
    // the trailing edge: from the body (behind the shoulder) out to the innermost primary
    let root = [shoulder[0] - 7.0, shoulder[1] - 1.0];
    let mut f = Fig::new(pl.line);
    f.line(at(shoulder), at(wrist), 3.4, dim(pl.wing));
    for (k, u) in [0.35f32, 0.65, 0.92].iter().enumerate() {
        let from = lerp(shoulder, wrist, *u);
        let to = lerp(root, tips[0], 0.3 + 0.3 * k as f32);
        f.line(at(from), at(to), 2.4, dim(pl.wing));
    }
    for (k, tip) in tips.iter().enumerate() {
        f.line(at(wrist), at(*tip), 2.0 - 0.15 * k as f32, dim(pl.wing));
    }
    f.details();
    // the coverts' tone along the leading edge, and the feathers' lines
    f.line(
        at(lerp(shoulder, wrist, 0.1)),
        at(wrist),
        1.6,
        dim(pl.wing_tone),
    );
    for tip in &tips[..3] {
        f.line(at(lerp(wrist, *tip, 0.3)), at(*tip), 0.3, pl.line);
    }
    for u in [0.45f32, 0.75] {
        f.line(
            at(lerp(shoulder, wrist, u)),
            at(lerp(root, tips[0], u)),
            0.3,
            pl.line,
        );
    }
    f.paint(p, pen, 0.8);
}

/// The masses of a bird's body, head and neck: (centre, radius), in its units before the lift.
fn masses(head: [f32; 2], puff: f32) -> [([f32; 2], f32); 6] {
    [
        ([-8.5, 13.5], 3.8),
        ([-4.5, 14.3], 5.6 + puff * 0.4),
        ([0.5, 14.5], 7.0 + puff * 0.5),
        ([5.5, 15.5], 7.0 + puff * 0.6),
        ([7.8, 20.5], 4.8 + puff * 0.3),
        (head, 5.6 + puff * 0.3),
    ]
}

/// The legs (standing, or tucked back in flight) with the player's bands on them, and the tail.
fn legs_and_tail(f: &mut Fig, pl: &Plumage, pose: &Pose, y: f32, band: Option<Rgba>) {
    let legs: [([f32; 2], [f32; 2]); 2] = if pose.flying {
        [([-1.0, 10.0], [-7.0, 5.5]), ([2.0, 10.0], [-4.0, 5.0])]
    } else {
        [([-2.0, 9.0], [-3.0, 0.0]), ([3.0, 9.0], [4.0, 0.0])]
    };
    for (a, b) in legs {
        f.line(up(a, y), up(b, y), 1.1, pl.legs);
        if !pose.flying {
            // the foot: three toes forward, one back, gripping the floor
            for (dx, dy) in [(3.6, 0.0), (2.6, -0.9), (-2.2, 0.0)] {
                f.line(up(b, y), up([b[0] + dx, b[1] + dy], y), 0.6, pl.legs);
            }
        }
    }
    if let Some(c) = band {
        // a field worker's bands, high on each shank: the player's colour over a narrow metal band
        for (a, b) in legs {
            let at = |u: f32| [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
            f.line(up(at(0.18), y), up(at(0.42), y), 1.7, c);
            f.line(
                up(at(0.52), y),
                up(at(0.6), y),
                1.4,
                [0.80, 0.82, 0.84, 1.0],
            );
        }
    }
    let tail_up = if pose.stunned { 7.0 } else { 0.0 };
    let tail = if pose.flying { -2.0 } else { 0.0 };
    let tip = [-22.0, 9.0 + tail_up + tail];
    f.line(up([-8.0, 13.5], y), up(tip, y), 2.6, pl.tail);
    let tip = [-21.0, 6.0 + tail_up + tail * 2.0];
    f.line(up([-8.0, 12.5], y), up(tip, y), 2.2, pl.tail);
}

/// The folded wing: shoulder, middle and the primaries' tips; displaying, he flicks it up.
fn folded_at(pose: &Pose) -> [[f32; 2]; 3] {
    let flick = pose.dance * (0.5 + 0.5 * pose.flick);
    [
        [-1.0, 19.5],
        [-8.5, 16.5 + 5.0 * flick],
        [-15.5, 13.0 + 9.0 * flick],
    ]
}

/// The folded wing painted over the body: its own line, its tone on top, the primaries' tips crossing.
fn folded_wing(f: &mut Fig, pl: &Plumage, w: [[f32; 2]; 3], y: f32) {
    let [wa, wm, wb] = w.map(|q| up(q, y));
    f.line(wa, wm, 4.6, pl.line);
    f.line(wm, wb, 2.4, pl.line);
    f.line(wa, wm, 3.9, pl.wing);
    f.line(wm, wb, 1.7, pl.wing);
    f.line(
        [wa[0], wa[1] + 1.6],
        [wm[0], wm[1] + 1.2],
        2.0,
        pl.wing_tone,
    );
    f.line([wm[0] + 2.0, wm[1] - 1.8], wb, 0.3, pl.line);
    f.line(
        [wm[0] + 3.5, wm[1] - 0.4],
        [wb[0] + 1.5, wb[1] + 0.8],
        0.3,
        pl.line,
    );
}

/// The head's place in this pose (units, before the lift).
fn head_of(pose: &Pose) -> [f32; 2] {
    if pose.dance > 0.3 {
        [9.5, 27.5]
    } else if pose.flying {
        [11.5, 22.5]
    } else {
        [10.5, 25.0]
    }
}

/// The catch of light along the gloss, and the face: the eye's iris, pupil and catch of light, the gape.
fn face(f: &mut Fig, pl: &Plumage, h: [f32; 2], y: f32) {
    f.line(up([-3.5, 19.8], y), up([3.5, 21.6], y), 0.7, pl.catch);
    f.disc([h[0] - 0.6, h[1] + 3.8], 0.9, pl.catch);
    f.disc([h[0] + 1.6, h[1] + 1.0], 2.3, pl.eye);
    f.disc([h[0] + 1.9, h[1] + 1.0], 0.95, crate::cels::INK);
    f.disc([h[0] + 1.2, h[1] + 1.8], 0.5, [1.0, 1.0, 1.0, 1.0]);
    f.line(
        [h[0] + 4.6, h[1] - 1.5],
        [h[0] + 9.6, h[1] - 2.5],
        0.3,
        pl.line,
    );
}

/// One bird from its model: `band` is the player's colour on his legs.
pub fn bird(p: &mut Painter, pen: &Pen, pl: &Plumage, pose: Pose, band: Option<Rgba>) {
    shadow(p, pen, 28.0, pose.lift);
    let y = pose.lift + pose.bob;
    let puff = 2.2 * pose.dance;
    if pose.flying && pose.key == 0 {
        spread_wing(p, pen, pl, 0, y, true);
    }
    let mut f = Fig::new(pl.line);
    legs_and_tail(&mut f, pl, &pose, y, band);
    let head = head_of(&pose);
    let h = up(head, y);
    f.line(
        [h[0] + 4.0, h[1] - 0.8],
        [h[0] + 9.0, h[1] - 2.1],
        2.1,
        pl.bill,
    );
    f.line(
        [h[0] + 8.0, h[1] - 1.9],
        [h[0] + 11.0, h[1] - 2.9],
        1.0,
        pl.bill,
    );
    // the body's masses, painted first in the shadow tone: what's left of it after the body colour and
    // the gloss go on above is the shade under the bird
    let ms = masses(head, puff);
    for (c, r) in ms {
        f.disc(up(c, y), r, pl.under);
    }
    let folded = !pose.flying;
    let wing = folded_at(&pose);
    if folded {
        f.line(up(wing[0], y), up(wing[1], y), 4.6, pl.wing);
        f.line(up(wing[1], y), up(wing[2], y), 2.4, pl.wing);
    }
    f.details();
    for (c, r) in ms {
        f.disc(up([c[0] + 0.3, c[1] + 1.2], y), r - 1.1, pl.body);
    }
    for (c, r) in ms {
        if r > pl.sheen_in + 0.6 {
            f.disc(up([c[0], c[1] + pl.sheen_up], y), r - pl.sheen_in, pl.sheen);
        }
    }
    if folded {
        folded_wing(&mut f, pl, wing, y);
    }
    if let Some(sc) = pl.scallop {
        for k in 0..4 {
            let x = -1.5 + 2.6 * k as f32;
            for row in [9.0, 12.0] {
                f.line(up([x, row], y), up([x + 1.5, row + 0.9], y), 0.55, sc);
            }
        }
    }
    face(&mut f, pl, h, y);
    f.paint(p, pen, 0.9);
    if pose.flying {
        spread_wing(p, pen, pl, pose.key, y, false);
    }
}

/// The bill's tip, where a held thing is.
fn bill_tip(pen: &Pen, pose: &Pose) -> [f32; 2] {
    let y = pose.lift + pose.bob;
    let head = head_of(pose);
    pen.at([head[0] + 11.0, head[1] + y - 3.0])
}

/// A male satin bowerbird, in his player's colour bands. `holding` is what's in his bill; displaying, he
/// holds one up.
pub fn male(p: &mut Painter, pen: &Pen, pose: Pose, holding: Option<Kind>, band: Rgba) {
    bird(p, pen, &MALE, pose, Some(band));
    let shown = holding.or((pose.dance > 0.7).then_some(Kind::Feather));
    if let Some(k) = shown {
        item_at(p, bill_tip(pen, &pose), k, 0.5, pen.s * 0.8);
    }
}

/// The female, a "green bird": olive above, cream scalloped below, blue-eyed.
pub fn female(p: &mut Painter, pen: &Pen, drawing: u32, flying: bool) {
    bird(p, pen, &FEMALE, Pose::resting(drawing, flying), None);
}

/// A crimson rosella crossing overhead, its shadow on the floor far below.
pub fn rosella(p: &mut Painter, r: &Rosella, seat: &Seat, ppp: f64, drawing: u32) {
    let ahead = seat.to_local([r.p[0] + r.v[0], r.p[1] + r.v[1]])[0] - seat.to_local(r.p)[0];
    let face = if ahead >= 0.0 { 1.0 } else { -1.0 };
    let pen = Pen::new(r.p, seat, ppp, 1.45, face).drawing(drawing);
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
    let (wrist, tips) = wing_key(drawing % 4);
    let w = |q: [f32; 2]| [q[0] * 0.8, q[1] * 0.8 - 14.0];
    let mut f = Fig::new(CRIMSON_LINE);
    f.line([-6.0, 0.0], [-24.0, -3.0], 2.6, NAVY);
    f.line([-6.0, 0.0], [7.0, 2.0], 6.0, CRIMSON);
    f.disc([10.0, 4.0], 4.8, CRIMSON);
    f.line(w([1.0, 19.0]), w(wrist), 3.6, ROSELLA_BLUE);
    for tip in tips {
        f.line(w(wrist), w(tip), 1.7, ROSELLA_BLUE);
    }
    f.details();
    f.line(w([1.0, 19.0]), w(wrist), 1.6, NAVY);
    f.disc([10.0, 1.8], 2.0, CHEEK);
    f.disc([12.0, 5.0], 1.0, CRIMSON_LINE);
    f.line([14.0, 4.0], [16.0, 2.5], 1.2, [0.90, 0.88, 0.74, 1.0]);
    f.paint(p, &pen, 0.8);
}

/// The female at her place: flying while far from where she's going.
pub fn female_at(p: &mut Painter, f: &Female, g: &Game, ppp: f64, drawing: u32) {
    // she's upright for whoever's half she is in
    let s = usize::from(g.bowers[1].seat.contains(f.p));
    let seat = g.bowers[s].seat;
    let d = (f.to[0] - f.p[0]).hypot(f.to[1] - f.p[1]);
    let face = f.face * if s == 1 { -1.0 } else { 1.0 };
    let pen = Pen::new(f.p, &seat, ppp, 1.5, face).drawing(drawing);
    female(p, &pen, drawing, d > 12.0);
}
