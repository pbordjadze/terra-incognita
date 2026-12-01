//! The model sheet and the drawings made from it. As an animator draws a bird turning from a model sheet,
//! each species here is a model (its wings' outline, its fingers, its tail, where it is dark beneath) turned
//! to twelve headings and four poses (soaring banked in a turn, gliding with the hand swept back, two
//! wingbeats) and seen from below, as we see them from the hilltop. Each drawing is inked with a pressed
//! pen and painted on the back of its cel in the few greys the cel paints came in (`raster.rs`), once, at
//! open; the camera then photographs whichever drawing a bird's pose calls for (`camera.rs`). A bird
//! turning left is the drawing of one turning right, the cel turned over.

use crate::raster::Sheet;

/// The drawings' cells (px) and how many across the atlas.
pub const CELL: usize = 96;
pub const COLS: usize = 20;
pub const HEADINGS: usize = 12;
pub const POSES: usize = 4;
pub const KINDS: usize = 5;
/// How far below a bird we look from (rad): two drawings of each, near our eye's height and well above it.
pub const ELEVS: [f32; 2] = [0.3, 0.8];
/// The most a drawing's wings tip towards us (rad).
const TILT: f32 = 0.3;
pub const SOAR: usize = 0;
pub const GLIDE: usize = 1;
pub const FLAP: usize = 2;
const INK: f32 = 0.06;

/// One species as its model sheet draws it (lengths in its wingspan).
pub struct Model {
    pub name: &'static str,
    /// true wingspan (m)
    pub span: f64,
    chord: f32,
    fingers: usize,
    finger: f32,
    tail: f32,
    tail_w: f32,
    /// the tail's end: below 0 rounded, above 0 forked
    fork: f32,
    neck: f32,
    head: f32,
    /// the wings held up in a V (rad), and the hand bent down (an arched wing)
    dihedral: f32,
    droop: f32,
    under: f32,
    upper: f32,
    dark: f32,
    carpal: bool,
    bands: bool,
}

/// European honey buzzard, steppe buzzard, black kite, marsh harrier, lesser spotted eagle.
pub const MODELS: [Model; KINDS] = [
    Model {
        name: "honey buzzard",
        span: 1.35,
        chord: 0.30,
        fingers: 6,
        finger: 0.08,
        tail: 0.27,
        tail_w: 0.15,
        fork: -0.03,
        neck: 0.09,
        head: 0.035,
        dihedral: 0.0,
        droop: 0.10,
        under: 0.56,
        upper: 0.34,
        dark: 0.12,
        carpal: true,
        bands: true,
    },
    Model {
        name: "steppe buzzard",
        span: 1.2,
        chord: 0.29,
        fingers: 5,
        finger: 0.08,
        tail: 0.19,
        tail_w: 0.15,
        fork: -0.04,
        neck: 0.08,
        head: 0.045,
        dihedral: 0.10,
        droop: 0.0,
        under: 0.46,
        upper: 0.32,
        dark: 0.14,
        carpal: true,
        bands: false,
    },
    Model {
        name: "black kite",
        span: 1.5,
        chord: 0.22,
        fingers: 5,
        finger: 0.07,
        tail: 0.26,
        tail_w: 0.14,
        fork: 0.045,
        neck: 0.09,
        head: 0.04,
        dihedral: 0.0,
        droop: 0.16,
        under: 0.34,
        upper: 0.30,
        dark: 0.12,
        carpal: false,
        bands: false,
    },
    Model {
        name: "marsh harrier",
        span: 1.25,
        chord: 0.21,
        fingers: 5,
        finger: 0.06,
        tail: 0.27,
        tail_w: 0.10,
        fork: -0.01,
        neck: 0.07,
        head: 0.04,
        dihedral: 0.26,
        droop: 0.0,
        under: 0.40,
        upper: 0.30,
        dark: 0.10,
        carpal: false,
        bands: false,
    },
    Model {
        name: "lesser spotted eagle",
        span: 1.6,
        chord: 0.30,
        fingers: 7,
        finger: 0.10,
        tail: 0.17,
        tail_w: 0.14,
        fork: -0.03,
        neck: 0.10,
        head: 0.05,
        dihedral: 0.02,
        droop: 0.08,
        under: 0.32,
        upper: 0.28,
        dark: 0.10,
        carpal: false,
        bands: false,
    },
];

/// The view of a drawing: where the bird faces (0: away from us, turning to its left as it grows),
/// its bank (its right wing down), and how far below it we look from.
struct Turn {
    heading: f32,
    bank: f32,
    elev: f32,
}

impl Turn {
    /// A model point (x out along the right wing, y up, z forward) as drawn: (across, up, depth).
    fn see(&self, p: [f32; 3]) -> [f32; 3] {
        let (sb, cb) = self.bank.sin_cos();
        let x = p[0] * cb + p[1] * sb;
        let y = p[1] * cb - p[0] * sb;
        let (sh, ch) = self.heading.sin_cos();
        let xx = x * ch + p[2] * sh;
        let z = -x * sh + p[2] * ch;
        let (se, ce) = self.elev.sin_cos();
        [xx, y * ce - z * se, y * se + z * ce]
    }
}

/// A part of the drawing: its outline in the model, its paint, what's painted on it beneath.
struct Part {
    pts: Vec<[f32; 3]>,
    normal: [f32; 3],
    under: f32,
    upper: f32,
    marks: Vec<(Vec<[f32; 3]>, f32)>,
}

/// The right wing's outline and its marks (mirrored for the left), in a pose: `sweep` the hand swept back,
/// `lift` the wing raised (a wingbeat), as the arm's and hand's angles.
fn wing(m: &Model, side: f32, sweep: f32, lift: f32) -> Part {
    // a raptor is nearly all wing: the hand's chord a little under a quarter of the span
    let c = m.chord * 0.68;
    let wrist = [0.30, 0.26 * c];
    // the leading edge, from the body out to the hand, curving as a pen draws it
    let lead = smooth(&[
        [0.04, 0.24 * c],
        [0.13, 0.33 * c],
        [0.23, 0.32 * c],
        wrist,
        [0.39, 0.16 * c],
    ]);
    // the fingers: the primaries' tips spread, fanned from forward to back, longest in the middle
    let n = m.fingers.max(1);
    let fb0 = [0.41, 0.12 * c];
    let fb1 = [0.39, -0.40 * c];
    let mut fingers: Vec<[f32; 2]> = Vec::new();
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let base = [
            fb0[0] + (fb1[0] - fb0[0]) * u,
            fb0[1] + (fb1[1] - fb0[1]) * u,
        ];
        let ang: f32 = 0.30 - 0.85 * u;
        let len = m.finger * (0.75 + 0.5 * (std::f32::consts::PI * u).sin());
        let dir = [ang.cos(), ang.sin()];
        let nrm = [-dir[1], dir[0]];
        let half = 0.42 * (fb0[1] - fb1[1]) / n as f32;
        let tip = [base[0] + dir[0] * len, base[1] + dir[1] * len];
        fingers.push([base[0] + nrm[0] * half, base[1] + nrm[1] * half]);
        fingers.push([tip[0] + nrm[0] * half * 0.45, tip[1] + nrm[1] * half * 0.45]);
        fingers.push([tip[0] + dir[0] * half * 0.3, tip[1] + dir[1] * half * 0.3]);
        fingers.push([tip[0] - nrm[0] * half * 0.45, tip[1] - nrm[1] * half * 0.45]);
        fingers.push([base[0] - nrm[0] * half * 0.7, base[1] - nrm[1] * half * 0.7]);
    }
    // the trailing edge: the inner primaries, then the secondaries' bulge, back to the body
    let trail = smooth(&[
        fb1,
        [0.32, -0.62 * c],
        [0.23, -0.70 * c],
        [0.14, -0.68 * c],
        [0.05, -0.55 * c],
    ]);
    let mut out = lead.clone();
    out.extend(&fingers);
    out.extend(&trail);
    let to3 = |p: [f32; 2]| -> [f32; 3] { place(m, p, wrist, side, sweep, lift) };
    let pts: Vec<[f32; 3]> = out.iter().map(|&p| to3(p)).collect();
    let mut marks = Vec::new();
    // what shows from below: the dark fingers, the dark trailing edge, the carpal patch
    let mut tips = vec![to3([0.38, 0.12 * c])];
    tips.extend(fingers.iter().map(|&p| to3(p)));
    tips.push(to3([0.36, -0.45 * c]));
    marks.push((tips, 0.3 * m.dark + 0.7 * m.under));
    let band: Vec<[f32; 2]> = trail
        .iter()
        .copied()
        .chain(trail.iter().rev().map(|p| [p[0], p[1] + 0.12 * c]))
        .collect();
    marks.push((
        band.iter().map(|&p| to3(p)).collect(),
        (m.under * 0.6 + m.dark * 0.4).min(m.under),
    ));
    if m.carpal {
        let k: Vec<[f32; 3]> = (0..12)
            .map(|i| {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                to3([0.31 + 0.03 * a.cos(), 0.05 * c + 0.1 * c * a.sin()])
            })
            .collect();
        marks.push((k, m.dark + 0.08));
    }
    let (s, cs) = (m.dihedral + lift).sin_cos();
    Part {
        pts,
        normal: [-side * s, cs, 0.0],
        under: m.under,
        upper: m.upper,
        marks,
    }
}

/// A curve through points, as a pen runs through them (Catmull-Rom, four steps a span).
fn smooth(p: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    for i in 0..p.len() - 1 {
        let p0 = p[i.saturating_sub(1)];
        let p1 = p[i];
        let p2 = p[i + 1];
        let p3 = p[(i + 2).min(p.len() - 1)];
        for k in 0..4 {
            let t = k as f32 / 4.0;
            let t2 = t * t;
            let t3 = t2 * t;
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (-a + c) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
    }
    out.push(p[p.len() - 1]);
    out
}

/// A wing's outline point (x out, z forward) placed in the model: the hand swept back about the wrist, the
/// wing raised in its V and its beat, the hand bent down.
fn place(m: &Model, p: [f32; 2], wrist: [f32; 2], side: f32, sweep: f32, lift: f32) -> [f32; 3] {
    let mut q = p;
    if q[0] > wrist[0] {
        let d = [q[0] - wrist[0], q[1] - wrist[1]];
        let (s, c) = sweep.sin_cos();
        q = [
            wrist[0] + d[0] * c + d[1] * s,
            wrist[1] - d[0] * s + d[1] * c,
        ];
    }
    let up = m.dihedral + lift;
    let mut y = q[0] * up.sin();
    let x = q[0] * up.cos();
    if q[0] > wrist[0] {
        y -= (q[0] - wrist[0]) * (m.droop + lift * 0.6);
    }
    [side * x, y, q[1]]
}

fn body(m: &Model) -> Vec<Part> {
    let ring = |cz: f32, len: f32, wid: f32, n: usize| -> Vec<[f32; 3]> {
        (0..n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [wid * a.cos(), -0.01, cz + len * a.sin()]
            })
            .collect()
    };
    // the tail: from under the body to its end, rounded or forked
    let t0 = -0.06;
    let t1 = t0 - 0.75 * m.tail;
    let w0 = 0.05;
    let w1 = 0.5 * m.tail_w;
    let mut tail = vec![[w0, -0.005, t0], [w1, -0.005, t1 + m.fork.max(0.0)]];
    for i in 1..8 {
        let u = i as f32 / 8.0;
        let x = w1 * (1.0 - 2.0 * u);
        let bow = if m.fork > 0.0 {
            m.fork * (1.0 - (2.0 * u - 1.0).abs())
        } else {
            m.fork * (1.0 - (2.0 * u - 1.0).powi(2))
        };
        tail.push([x, -0.005, t1 + bow]);
    }
    tail.push([-w1, -0.005, t1 + m.fork.max(0.0)]);
    tail.push([-w0, -0.005, t0]);
    let mut marks = Vec::new();
    if m.bands {
        for k in [0.35f32, 0.55, 0.9] {
            let z = t0 - m.tail * k;
            let wz = w0 + (w1 - w0) * k;
            let d = if k > 0.8 { 0.05 } else { 0.025 };
            marks.push((
                vec![
                    [wz, -0.006, z + d * 0.5],
                    [wz + 0.005, -0.006, z - d * 0.5],
                    [-wz - 0.005, -0.006, z - d * 0.5],
                    [-wz, -0.006, z + d * 0.5],
                ],
                m.dark + 0.1,
            ));
        }
    }
    let neck = vec![
        [0.035, -0.012, 0.06],
        [0.025, -0.012, 0.065 + 0.6 * m.neck],
        [-0.025, -0.012, 0.065 + 0.6 * m.neck],
        [-0.035, -0.012, 0.06],
    ];
    vec![
        Part {
            pts: tail,
            normal: [0.0, 1.0, 0.0],
            under: (m.under + 0.06).min(0.9),
            upper: m.upper,
            marks,
        },
        Part {
            pts: ring(0.0, 0.085, 0.05, 18),
            normal: [0.0, 1.0, 0.0],
            under: m.under - 0.08,
            upper: m.upper,
            marks: Vec::new(),
        },
        Part {
            pts: neck,
            normal: [0.0, 1.0, 0.0],
            under: m.under - 0.04,
            upper: m.upper,
            marks: Vec::new(),
        },
        Part {
            pts: ring(0.065 + 0.6 * m.neck, m.head * 1.1, m.head * 0.85, 14),
            normal: [0.0, 1.0, 0.0],
            under: m.under - 0.12,
            upper: m.upper - 0.05,
            marks: Vec::new(),
        },
    ]
}

/// The pose's sweep, wing lift and bank.
fn pose(p: usize) -> (f32, f32, f32) {
    match p {
        // a soaring raptor's wings held in a shallow V
        SOAR => (0.05, 0.1, 0.42),
        GLIDE => (0.55, -0.02, 0.0),
        FLAP => (0.18, 0.45, 0.0),
        _ => (0.25, -0.35, 0.0),
    }
}

/// Draws one drawing into its cell of the sheet: species `k`, pose `p`, heading `j` of twelve.
pub fn draw(sheet: &mut Sheet, e: usize, k: usize, p: usize, j: usize) {
    let m = &MODELS[k];
    let (sweep, lift, bank) = pose(p);
    let heading = j as f32 / HEADINGS as f32 * std::f32::consts::TAU;
    let elev = ELEVS[e];
    // Crossing our view, a bird's bank and our looking up both tip its wings towards us; past a little
    // of that the drawing reads as an upright bar, not a bird, so the drawing banks it only as far as
    // keeps its wings a thin line or a shallow V (a cartoonist's cheat on the model sheet).
    let towards = -heading.sin() * elev;
    let tilt = bank + towards;
    let bank = if tilt.abs() > TILT {
        TILT.copysign(tilt) - towards
    } else {
        bank
    };
    let turn = Turn {
        heading,
        bank,
        elev,
    };
    let mut parts = body(m);
    parts.push(wing(m, 1.0, sweep, lift));
    parts.push(wing(m, -1.0, sweep, lift));
    // far parts first
    let depth = |pt: &Part| -> f32 {
        pt.pts.iter().map(|&q| turn.see(q)[2]).sum::<f32>() / pt.pts.len() as f32
    };
    parts.sort_by(|a, b| {
        depth(b)
            .partial_cmp(&depth(a))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let cell = (((e * KINDS + k) * POSES + p) * HEADINGS + j) as f32;
    let ox = (cell as usize % COLS * CELL) as f32;
    let oy = (cell as usize / COLS * CELL) as f32;
    let s = CELL as f32 * 0.9;
    let to_px = |q: [f32; 3]| -> [f32; 2] {
        [
            ox + 0.5 * CELL as f32 + q[0] * s,
            oy + 0.5 * CELL as f32 - q[1] * s,
        ]
    };
    for part in &parts {
        let n = turn.see(part.normal);
        let beneath = n[2] > 0.0;
        let pts: Vec<[f32; 2]> = part.pts.iter().map(|&q| to_px(turn.see(q))).collect();
        sheet.fill(&pts, if beneath { part.under } else { part.upper });
        if beneath {
            for (mk, tone) in &part.marks {
                let mp: Vec<[f32; 2]> = mk.iter().map(|&q| to_px(turn.see(q))).collect();
                sheet.fill(&mp, *tone);
            }
        }
        sheet.stroke(&pts, 3.0, 0.5, true, INK);
    }
}

/// Which drawing a bird is: its species, pose, and heading relative to our line of sight (rad, 0 flying
/// away from us); a bird circling the other way is the cel turned over.
pub fn index(elev: usize, kind: usize, pose: usize, rel: f64, mirror: bool) -> (usize, bool) {
    let r = if mirror { -rel } else { rel };
    let f = r / std::f64::consts::TAU * HEADINGS as f64;
    let mut j = f.round() as i64;
    // flying straight at us or away, a bird is a wing's edge and a blob of body: it is drawn a step
    // turned, as it is a moment before or after
    if j.rem_euclid(HEADINGS as i64 / 2) == HEADINGS as i64 / 4 {
        j += if f < j as f64 { -1 } else { 1 };
    }
    let j = j.rem_euclid(HEADINGS as i64) as usize;
    (
        ((elev * KINDS + kind) * POSES + pose) * HEADINGS + j,
        mirror,
    )
}

/// The atlas's size in px.
pub fn atlas_size() -> [usize; 2] {
    let n = ELEVS.len() * KINDS * POSES * HEADINGS;
    [COLS * CELL, n.div_ceil(COLS) * CELL]
}
