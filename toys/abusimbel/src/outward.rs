//! The shot each morning opens on, before the cut to the gods: the other way, from the sanctuary out. The
//! temple's rooms recede down the axis, one doorway framed in the next, to the bright façade doorway 60 m
//! off, the lake and the far hills in it; the sun, drawn as the cartoons drew it with a face, comes up over
//! the hills there, and its light runs down the axis along the floor toward us. The rooms are `sun::ROOMS`,
//! the light is `sun::slice` (where the beam is at each depth), the sun's place in the doorway its bearing
//! off the axis and its height. Drawn big and lifted a little above where it really stands, so that the
//! cartoon sun can be seen in a doorway a few pixels wide (ours).

use crate::brush::Brush;
use crate::sun::{self, Beam, ROOMS};
use crate::view::SY;

/// Where we stand looking out: in the sanctuary, before the gods.
const EYE: [f64; 3] = [0.0, 1.7, 58.6];

#[derive(Clone, Copy, Debug)]
pub struct Out {
    pub f: f64,
    pub c: [f64; 2],
}

impl Out {
    pub fn new(f: f64, size: [f64; 2]) -> Out {
        Out {
            f,
            c: [size[0] * 0.5, size[1] * 0.4],
        }
    }

    /// A point of the temple on the screen, looking out (so north is on the left).
    pub fn at(&self, p: [f64; 3]) -> [f32; 2] {
        let d = (EYE[2] - p[2]).max(0.05);
        let k = self.f / d;
        [
            (self.c[0] - p[0] * k) as f32,
            (self.c[1] - (p[1] - EYE[1]) * k * SY) as f32,
        ]
    }

    fn quad(&self, pts: [[f64; 3]; 4]) -> [[f32; 2]; 4] {
        pts.map(|p| self.at(p))
    }

    /// Where on the screen a direction toward the sky lies (across and up per metre out).
    fn toward(&self, across: f64, up: f64) -> [f32; 2] {
        [
            (self.c[0] + across * self.f) as f32,
            (self.c[1] - up * self.f * SY) as f32,
        ]
    }
}

/// The sky and the lake in the façade's doorway, and the rooms, the farthest first: each room's floor,
/// ceiling and walls, then the wall facing us around the doorway into it.
pub fn paint_bg(b: &mut Brush, o: &Out, size: [f32; 2]) {
    b.fill(
        &[
            [0.0, 0.0],
            [size[0], 0.0],
            [size[0], size[1]],
            [0.0, size[1]],
        ],
        0.08,
        0.1,
        6.0,
    );
    // through the façade's door: the dawn sky, pale, and the lake
    let d = ROOMS[0];
    let sky = o.quad([
        [-d.hw, d.h, 0.0],
        [d.hw, d.h, 0.0],
        [d.hw, 0.0, 0.0],
        [-d.hw, 0.0, 0.0],
    ]);
    b.fill(&sky, 0.66, 0.9, 1.0);
    let hz = o.toward(0.0, 0.004)[1];
    let lake = [[sky[0][0], hz], [sky[1][0], hz], sky[2], sky[3]];
    b.fill(&lake, 0.62, 0.5, 1.0);
    for (i, r) in ROOMS.iter().enumerate() {
        let (z0, z1) = (r.z0, r.z1.min(EYE[2] - 0.3));
        let tone = 0.14 + 0.02 * i as f32;
        b.fill(
            &o.quad([
                [-r.hw, 0.0, z1],
                [r.hw, 0.0, z1],
                [r.hw, 0.0, z0],
                [-r.hw, 0.0, z0],
            ]),
            tone + 0.1,
            tone + 0.04,
            4.0,
        );
        b.fill(
            &o.quad([
                [-r.hw, r.h, z0],
                [r.hw, r.h, z0],
                [r.hw, r.h, z1],
                [-r.hw, r.h, z1],
            ]),
            tone,
            tone + 0.04,
            4.0,
        );
        for s in [-1.0, 1.0] {
            b.fill(
                &o.quad([
                    [s * r.hw, r.h, z0],
                    [s * r.hw, r.h, z1],
                    [s * r.hw, 0.0, z1],
                    [s * r.hw, 0.0, z0],
                ]),
                tone + 0.06,
                tone + 0.02,
                4.0,
            );
        }
        if i == 1 {
            pillars(b, o, r.z0, r.z1);
        }
        // the wall around this room's far doorway, where the room before it is narrower
        if i > 0 {
            let p = ROOMS[i - 1];
            if p.hw < r.hw || p.h < r.h {
                let (hw, h) = (p.hw.min(r.hw), p.h.min(r.h));
                let z = r.z0;
                let t = tone + 0.08;
                for band in [
                    [[-r.hw, r.h, z], [r.hw, r.h, z], [r.hw, h, z], [-r.hw, h, z]],
                    [[-r.hw, h, z], [-hw, h, z], [-hw, 0.0, z], [-r.hw, 0.0, z]],
                    [[hw, h, z], [r.hw, h, z], [r.hw, 0.0, z], [hw, 0.0, z]],
                ] {
                    b.fill(&o.quad(band), t, t - 0.03, 3.0);
                }
                let fr = o.quad([[-hw, h, z], [hw, h, z], [hw, 0.0, z], [-hw, 0.0, z]]);
                b.polyline(&[fr[3], fr[0], fr[1], fr[2]], 1.6, 0.03);
            }
        }
    }
}

/// The great hall's Osiride pillars, standing kings down either side of the aisle, in silhouette.
fn pillars(b: &mut Brush, o: &Out, z0: f64, z1: f64) {
    let n = 4;
    for j in 0..n {
        let z = z0 + (z1 - z0) * (j as f64 + 0.5) / n as f64;
        for s in [-1.0, 1.0] {
            let x = s * 3.1;
            let body = o.quad([
                [x - 0.55, 7.2, z],
                [x + 0.55, 7.2, z],
                [x + 0.6, 0.0, z],
                [x - 0.6, 0.0, z],
            ]);
            b.fill(&body, 0.12, 0.1, 3.0);
            let k = (o.f / (EYE[2] - z)) as f32;
            b.dot(o.at([x, 7.6, z]), 0.42 * k, 0.12);
            // the tall crown
            b.fill(
                &o.quad([
                    [x - 0.25, 8.6, z],
                    [x + 0.25, 8.6, z],
                    [x + 0.3, 7.8, z],
                    [x - 0.3, 7.8, z],
                ]),
                0.12,
                0.12,
                2.0,
            );
        }
    }
}

/// The sun in the doorway, rising over the hills, and its light along the axis toward us, reaching in as far
/// as `reach` (m from the façade: the cartoon lets you watch it come). `alt` is the sun's height (degrees);
/// `beam` the light inside; `t` the clock, for the sun's face.
pub fn paint_light(b: &mut Brush, o: &Out, beam: &Beam, doors: bool, alt: f64, t: f64, reach: f64) {
    let d = ROOMS[0];
    let door = o.quad([
        [-d.hw, d.h, 0.0],
        [d.hw, d.h, 0.0],
        [d.hw, 0.0, 0.0],
        [-d.hw, 0.0, 0.0],
    ]);
    // (looking out, north is on the left: order the doorway's edges on the screen)
    let (dx0, dx1) = (door[0][0].min(door[1][0]), door[0][0].max(door[1][0]));
    let hz = o.toward(0.0, 0.004)[1];
    // the dawn outside, bright through the doorway (the second exposure, as the beam is)
    let w = (dx1 - dx0) * 0.5;
    let mx = (dx0 + dx1) * 0.5;
    b.light(
        [mx, door[0][1] + w],
        [mx, door[2][1] - w],
        w,
        2.0 * b.ppp,
        0.9,
        0.05,
    );
    // the sun: drawn three times its size and a degree higher than it stands (ours, to be seen)
    let r = (0.014 * o.f) as f32;
    let shown = (alt + 1.0).to_radians().tan();
    let c = o.toward(beam.tx, shown);
    if c[0] + r > dx0 && c[0] - r < dx1 {
        b.dot(c, r * 1.8, 0.8);
        b.dot(c, r + 1.5 * b.ppp, 0.1);
        b.dot(c, r, 0.98);
        // its eyes, looking down the axis at us, and blinking now and then
        let open = if (t * 0.4).fract() < 0.05 { 0.25 } else { 1.0 };
        for s in [-1.0f32, 1.0] {
            let e = [c[0] + s * r * 0.35, c[1] - r * 0.15];
            b.p.line(
                [e[0], e[1] - r * 0.12 * open],
                [e[0], e[1] + r * 0.12 * open],
                r * 0.09,
                0.8,
                [0.1, 0.0, 0.0, 1.0],
            );
        }
        b.polyline(
            &[
                [c[0] - r * 0.42, c[1] + r * 0.25],
                [c[0], c[1] + r * 0.5],
                [c[0] + r * 0.42, c[1] + r * 0.25],
            ],
            1.6,
            0.1,
        );
        b.light(
            c,
            c,
            r * 1.2,
            r * 2.2,
            1.0,
            0.6 * beam.power.max(0.3) as f32,
        );
    }
    // the far hills over the lake, laid over the sun's lower half
    let hill = |x: f32| {
        hz - (6.0 + 5.0 * ((x - dx0) * 0.06).sin() + 3.0 * ((x - dx0) * 0.17).sin()) * b.ppp
    };
    let mut x = dx0;
    let step = (dx1 - dx0) / 12.0;
    let mut pts = vec![[dx0, hz + 2.0 * b.ppp]];
    while x <= dx1 + 0.5 {
        pts.push([x, hill(x)]);
        x += step;
    }
    pts.push([dx1, hz + 2.0 * b.ppp]);
    b.fill(&pts, 0.3, 0.34, 1.0);
    let lk = [
        [dx0, hz + 2.0 * b.ppp],
        [dx1, hz + 2.0 * b.ppp],
        [dx1, door[2][1]],
        [dx0, door[3][1]],
    ];
    b.fill(&lk, 0.6, 0.48, 1.0);
    light_in(b, o, beam, doors, reach);
}

/// The light down the axis: the lit floor and the glow in the air, slice by slice toward us, as far as
/// `reach`.
fn light_in(b: &mut Brush, o: &Out, beam: &Beam, doors: bool, reach: f64) {
    if beam.power <= 0.0 {
        return;
    }
    let p = beam.power as f32;
    let mut z = 1.0;
    let mut last: Option<[f64; 3]> = None;
    while z < (EYE[2] - 0.5).min(reach) {
        if let Some(s) = sun::slice(z, beam, doors) {
            if let Some(l) = last {
                let q = o.quad([
                    [l[0], 0.0, z - 1.0],
                    [l[1], 0.0, z - 1.0],
                    [s[1], 0.0, z],
                    [s[0], 0.0, z],
                ]);
                let mid = [
                    (q[0][0] + q[1][0] + q[2][0] + q[3][0]) * 0.25,
                    (q[0][1] + q[2][1]) * 0.5,
                ];
                let w = (q[2][0] - q[3][0]).abs() * 0.5;
                let h = (q[2][1] - q[0][1]).abs() * 0.5 + 1.0;
                b.light(
                    [mid[0] - w * 0.6, mid[1]],
                    [mid[0] + w * 0.6, mid[1]],
                    h.max(w * 0.15),
                    h + 2.0,
                    0.9 * p,
                    0.0,
                );
            }
            // (the gauze only where the light is still far off: nearer, a slice is bigger than the screen)
            if z > EYE[2] - 12.0 {
                last = Some(s);
                z += 1.0;
                continue;
            }
            let a = o.at([s[0], s[2], z]);
            let e = o.at([s[1], 0.0, z]);
            let band = ((e[0] - a[0]).abs().min((e[1] - a[1]).abs()) * 0.5).clamp(3.0, 80.0);
            b.light(
                [a[0].min(e[0]) + band * 0.5, (a[1] + e[1]) * 0.5],
                [a[0].max(e[0]) - band * 0.5, (a[1] + e[1]) * 0.5],
                ((e[1] - a[1]).abs() * 0.5).max(1.0),
                band,
                0.0,
                0.012 * p,
            );
            last = Some(s);
        } else {
            last = None;
        }
        z += 1.0;
    }
}
