//! What lies on each glass, laid out afresh for every drawing (SOURCES.md › The style). From the bottom:
//!
//! 0. the sky painted on paper, the Deccan's flat-topped hills far off and the Ghats' line going away north,
//!    with threads of other waterfalls on it;
//! 1. the nearer ridges and the thumb of rock by the pass (Nanacha Angtha), with bands of fog on the paper
//!    under them, slid sideways a little each drawing, one band one way and the next the other;
//! 2. the scarp itself, its basalt in steps with moss on every ledge, the plateau's edge and the stream
//!    going over, the water's big lumps in white gouache, and under them the clouds, tracing paper riding up
//!    the face and lifted toward the camera as they come over the top;
//! 3. grass on the nearest glass, out of focus, bent by the gust, the rain's streaks, and under it the spray,
//!    torn tracing paper laid layer on layer where it is thickest.
//!
//! The hand moves only what moves, and never quite exactly (a fraction of a point each drawing); the camera
//! creeps on its tripod, and each glass slides by its own share of that (the parallax a multiplane is for).

use crate::air::{noise, Rng};
use crate::cuts::{outline, Cuts, Look, Shadow, CARD, CEL, GOUACHE, SPRAY};
use crate::water::Water;
use crate::weather::Sky;

/// How far each glass slides when the camera creeps (the nearer, the more).
const PAN: [f32; 4] = [0.12, 0.4, 1.0, 1.7];
/// The view: metres across the screen's width, and where the lip is (fractions of the screen).
const SPAN_M: f32 = 20.0;
const LIP: [f32; 2] = [0.36, 0.44];

#[derive(Clone, Copy)]
pub struct View {
    pub w: f32,
    pub h: f32,
    /// px a metre
    pub s: f32,
    pub lip: [f32; 2],
    /// px a point
    pub k: f32,
    /// the camera's creep (px at the plane in focus)
    pub cam: f32,
}

impl View {
    pub fn new(w: f32, h: f32, ppp: f32, cam: f32) -> View {
        // a wide screen (an iPad on its side) shows more height of the same scene, never less width
        let s = (w / SPAN_M).min(h / (SPAN_M * 1.6));
        View {
            w,
            h,
            s,
            lip: [w * LIP[0], h * LIP[1]],
            k: ppp,
            cam,
        }
    }
    /// A world point (m from the lip) on glass `p`, in px.
    pub fn at(&self, p: usize, q: [f32; 2]) -> [f32; 2] {
        [
            self.lip[0] + q[0] * self.s + self.cam * PAN[p],
            self.lip[1] - q[1] * self.s,
        ]
    }
    /// The world point under px `q` on the plane in focus.
    pub fn world(&self, q: [f32; 2]) -> [f32; 2] {
        [
            (q[0] - self.lip[0] - self.cam * PAN[2]) / self.s,
            (self.lip[1] - q[1]) / self.s,
        ]
    }
    pub fn horizon(&self) -> f32 {
        self.lip[1] + 0.035 * self.h
    }
}

/// What a drawing's pieces are, by range in the laid-out list, and the shadows the front glass's cast.
pub struct Laid {
    pub paper: [std::ops::Range<u32>; 4],
    pub pieces: [std::ops::Range<u32>; 4],
    pub shadow: Shadow,
}

/// The hand's error, the same piece the same way within one drawing: up to `amt` px either way.
pub fn wobble(seed: u32, frame: u32, amt: f32) -> [f32; 2] {
    let mut r = Rng((seed ^ frame.wrapping_mul(0x9e37_79b9)) | 1);
    r.u();
    [r.s() * amt, r.s() * amt]
}

pub fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// Glass 0: the far hills on the sky's paper.
fn far_hills(c: &mut Cuts, v: &View, t: f32) {
    let o = [v.cam * PAN[0], 0.0];
    let hz = v.horizon();
    // the Ghats' line going away north, on the valley side, palest
    let scarp: Vec<[f32; 2]> = (0..=24)
        .map(|i| {
            let x = i as f32 / 24.0 * v.w * 0.62 - 0.05 * v.w;
            let y = hz - 0.055 * v.h * (1.0 - i as f32 / 30.0)
                + (noise(i as f32 * 0.7, 1.0) - 0.5) * 0.012 * v.h;
            add([x, y], o)
        })
        .collect();
    let pale = Look::new([0.6, 0.64, 0.64, 1.0], 1.5 * v.k, CARD, 1.0);
    c.ribbon(&scarp, [0.0, 0.3 * v.h], &pale, o);
    // threads of water down its face: some blown back up as a plume at the top
    for i in 0..4 {
        let x = (0.06 + 0.13 * i as f32) * v.w + o[0];
        let top = hz - 0.05 * v.h * (1.0 - (x / v.w) * 0.6);
        let len = 0.035 * v.h;
        let line = [[x, top], [x + 0.6 * v.k, top + len * 0.5], [x, top + len]];
        let white = Look::new([0.84, 0.86, 0.85, 0.7], 1.2 * v.k, GOUACHE, 10.0 + i as f32);
        c.strip(&line, &[0.6 * v.k, 0.9 * v.k, 0.4 * v.k], &white);
        let puff = 4.0 * v.k * (1.0 + 0.3 * (t * 1.3 + i as f32).sin());
        c.blob(
            [x + puff * 0.6, top - puff * 0.7],
            &outline(
                [x + puff * 0.6, top - puff * 0.7],
                puff,
                1.2,
                0.8,
                0.5,
                i as f32 * 3.0,
                9,
            ),
            &white,
        );
    }
    // the Deccan's flat-topped hills, beyond the plateau
    let mesas = [(0.62, 0.30, 0.050), (0.86, 0.26, 0.036), (1.05, 0.2, 0.06)];
    let card = Look::new([0.5, 0.555, 0.565, 1.0], 1.5 * v.k, CARD, 2.0);
    for (j, &(cx, half, height)) in mesas.iter().enumerate() {
        let n = 16;
        let edge: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let u = i as f32 / n as f32 * 2.0 - 1.0;
                // flat top, stepped sides: the lava flows lie level
                let side = ((u.abs() - 0.55) / 0.45).clamp(0.0, 1.0);
                let steps = (side * 3.0).floor() / 3.0;
                let y = hz - height * v.h * (1.0 - steps)
                    + (noise(u * 3.0, j as f32) - 0.5) * 0.004 * v.h;
                add([(cx + u * half) * v.w, y], o)
            })
            .collect();
        c.ribbon(&edge, [0.0, 0.25 * v.h], &card, o);
    }
}

/// Glass 1: the nearer ridge on the valley side and the thumb of rock.
fn ridges(c: &mut Cuts, v: &View) {
    let o = [v.cam * PAN[1], 0.0];
    let hz = v.horizon();
    let grey = Look::new([0.34, 0.385, 0.38, 1.0], 1.2 * v.k, CARD, 3.0);
    // a spur of the scarp, nearer, dropping into the valley's cloud on the left
    let spur: Vec<[f32; 2]> = (0..=20)
        .map(|i| {
            let u = i as f32 / 20.0;
            let x = (-0.1 + 0.62 * u) * v.w;
            let drop = (u * 1.4).min(1.0);
            let y = hz - 0.02 * v.h
                + drop * drop * 0.14 * v.h
                + (noise(u * 9.0, 4.0) - 0.5) * 0.01 * v.h;
            add([x, y], o)
        })
        .collect();
    c.ribbon(&spur, [0.0, 1.0 * v.h], &grey, o);
    // the plateau beyond the edge, and on it the thumb (Nanacha Angtha)
    let back: Vec<[f32; 2]> = (0..=12)
        .map(|i| {
            let u = i as f32 / 12.0;
            add(
                [(0.45 + 0.65 * u) * v.w, hz - 0.012 * v.h - u * 0.01 * v.h],
                o,
            )
        })
        .collect();
    c.ribbon(&back, [0.0, 1.0 * v.h], &grey, o);
    let thumb = Look::new([0.45, 0.49, 0.49, 1.0], 1.5 * v.k, CARD, 4.0);
    let base = add([0.88 * v.w, hz - 0.016 * v.h], o);
    let tall = 0.055 * v.h;
    let line: Vec<[f32; 2]> = (0..=8)
        .map(|i| {
            let u = i as f32 / 8.0;
            [
                base[0] + u * 0.012 * v.w + (u * 2.2).sin() * 0.006 * v.w,
                base[1] - u * tall,
            ]
        })
        .collect();
    let wide: Vec<f32> = (0..=8)
        .map(|i| {
            let u = i as f32 / 8.0;
            // broad at the foot, a waist, a rounded thumb's end
            (0.03 - 0.012 * (u * 3.0).min(1.0) + 0.006 * (1.0 - ((u - 0.7) * 4.0).powi(2)).max(0.0))
                * v.w
                * (1.0 - (u - 0.85).max(0.0) * 5.0)
        })
        .collect();
    c.strip(&line, &wide, &thumb);
}

/// Glass 2's water: the lumps and big drops, white gouache flecks drawn out along their way.
fn flecks(c: &mut Cuts, v: &View, water: &Water, frame: u32) {
    let mut drawn = 0;
    for q in water.drops.iter() {
        if q.d < 0.0009 || drawn > 1000 {
            continue;
        }
        drawn += 1;
        let p = add(v.at(2, q.p), wobble(q.seed, frame, 0.35 * v.k));
        let lump = q.d > 0.006;
        // a lump a torn scrap of white; a drop a fleck drawn out along its way, as the eye smears it
        // near the lip the water is still in pieces, torn from the stream: a parcel standing for many
        // drops is cut as one scrap, larger the more it holds; high up it is only flecks in the spray
        let low = 1.0 - smooth(5.0, 14.0, q.p[1]);
        let held = 1.0 + 1.6 * low * (q.n.sqrt().min(6.0) / 6.0 + (q.d * 400.0).min(1.0));
        let r = if lump {
            (3.0 + 600.0 * q.d.min(0.035)) * v.k * 0.7
        } else {
            (0.9 + 350.0 * q.d) * v.k * 0.5 * held
        };
        let r = r.min(26.0 * v.k);
        let lump = lump || held > 1.8;
        let sp = (q.v[0] * q.v[0] + q.v[1] * q.v[1]).sqrt().max(0.01);
        let stretch = 1.0 + (sp * if lump { 0.06 } else { 0.25 }).min(3.0);
        let ang = (-q.v[1]).atan2(q.v[0]);
        let rough = if lump { 0.7 } else { 0.3 };
        let rim: Vec<[f32; 2]> = outline(
            [0.0, 0.0],
            r,
            stretch,
            1.0,
            rough,
            (q.seed % 97) as f32,
            if lump { 11 } else { 6 },
        )
        .into_iter()
        .map(|e| {
            let (s, co) = ang.sin_cos();
            [p[0] + e[0] * co - e[1] * s, p[1] + e[0] * s + e[1] * co]
        })
        .collect();
        let a = if lump { 0.97 } else { 0.75 } * fade(q.age);
        let look = Look::new(
            [0.9, 0.92, 0.91, a],
            0.8 * v.k,
            GOUACHE,
            (q.seed % 61) as f32,
        );
        c.blob(p, &rim, &look);
    }
}

/// A parcel fades in its last seconds before it is let go (water::LIFE).
fn fade(age: f32) -> f32 {
    ((crate::water::LIFE - age) / 3.0).clamp(0.0, 1.0)
}

/// Under glass 3: the spray, as density for the torn paper (glass.wgsl), and the near mist.
fn spray(c: &mut Cuts, v: &View, water: &Water) {
    for q in water.drops.iter() {
        let p = v.at(2, q.p);
        let mist = q.d < 0.0008;
        let (r, a) = if mist {
            (30.0 * v.k, (0.009 * q.n.sqrt()).min(0.16))
        } else {
            (
                (14.0 + 500.0 * q.d.min(0.02)) * v.k,
                (0.06 * q.n.sqrt()).min(0.3),
            )
        };
        // near the lip the water is pieces, not yet spray: the paper thickens only as it rises
        let aloft = if mist {
            0.15 + 0.85 * smooth(4.0, 14.0, q.p[1])
        } else {
            0.1 + 0.9 * smooth(5.0, 16.0, q.p[1])
        };
        let a = a * fade(q.age) * aloft;
        let look = Look::new([1.0, 1.0, 1.0, a], r, SPRAY, 0.0);
        let rim = outline(p, r, 1.0, 1.0, 0.0, 0.0, 7);
        c.blob(p, &rim, &look);
    }
}

/// Glass 3: grass close to the camera, bent by the gust, and the rain's streaks.
fn near(c: &mut Cuts, v: &View, water: &Water, gust: f32, frame: u32, t: f32) {
    let grass = Look::new([0.05, 0.07, 0.04, 1.0], 4.0 * v.k, CEL, 13.0);
    let o = v.cam * PAN[3];
    // clumps of monsoon grass close to the lens, rooted below the frame, bent by the gust
    let clumps = [(0.7, 0.22), (0.86, 0.3), (1.02, 0.25), (0.08, 0.12)];
    for (ci, &(cx, tall)) in clumps.iter().enumerate() {
        for b in 0..11u32 {
            let i = ci as u32 * 16 + b;
            let fi = i as f32;
            let root = [
                cx * v.w + o + (noise(fi, 9.0) - 0.5) * 0.08 * v.w,
                v.h * 1.01,
            ];
            let len = tall * v.h * (0.55 + 0.45 * noise(fi * 1.7, 6.0));
            let fan = (b as f32 / 10.0 - 0.55) * 0.9;
            // the gust lays it over toward the plateau, and it shivers
            let lean = fan + 0.55 * gust - 0.2 + 0.1 * gust * (t * 6.0 + fi * 1.9).sin();
            let mut line = Vec::with_capacity(7);
            let mut w = Vec::with_capacity(7);
            for j in 0..7 {
                let u = j as f32 / 6.0;
                let bend = lean * (0.3 + 0.7 * u * u);
                line.push(add(
                    [
                        root[0] + bend.sin() * len * u,
                        root[1] - bend.cos() * len * u,
                    ],
                    wobble(i, frame, 0.6 * v.k * u),
                ));
                w.push((1.0 - u * 0.92) * 3.2 * v.k);
            }
            c.strip(&line, &w, &grass);
        }
    }
    let rain = Look::new([0.82, 0.85, 0.85, 0.3], 0.9 * v.k, GOUACHE, 14.0);
    for q in water.rain.iter() {
        let p = v.at(3, q.p);
        let len = 0.12;
        let tail = [
            p[0] - q.v[0] * len * v.s * 0.4,
            p[1] + q.v[1] * len * v.s * 0.4,
        ];
        c.strip(&[tail, p], &[0.35 * v.k, 0.6 * v.k], &rain);
    }
}

/// Lays out one drawing: every glass's paper and pieces.
pub fn lay(
    c: &mut Cuts,
    v: &View,
    water: &Water,
    sky: &Sky,
    gust: f32,
    frame: u32,
    t: f32,
) -> Laid {
    c.clear();
    let mark = |c: &Cuts| c.v.len() as u32;
    let mut paper: [std::ops::Range<u32>; 4] = Default::default();
    let mut pieces: [std::ops::Range<u32>; 4] = Default::default();
    // glass 0
    let a = mark(c);
    far_hills(c, v, t);
    pieces[0] = a..mark(c);
    // the fog bands under glass 1
    let a = mark(c);
    sky.bands(c, v, frame);
    paper[1] = a..mark(c);
    let a = mark(c);
    ridges(c, v);
    pieces[1] = a..mark(c);
    // the clouds under glass 2
    let a = mark(c);
    sky.clouds(c, v, frame);
    paper[2] = a..mark(c);
    let a = mark(c);
    crate::scarp::scarp(c, v, frame, t, gust);
    pieces[2] = a..mark(c);
    // the spray under glass 3
    let a = mark(c);
    spray(c, v, water);
    sky.mist(c, v, frame);
    paper[3] = a..mark(c);
    let a = mark(c);
    crate::scarp::tongue(c, v, water, gust, frame);
    flecks(c, v, water, frame);
    near(c, v, water, gust, frame, t);
    pieces[3] = a..mark(c);
    // the front glass's pieces cast their shadows down onto the glass beneath, from the lamp above
    let shadow = Shadow {
        off: [0.9 * v.k, 3.5 * v.k],
        a: 0.3,
        soft: 6.0 * v.k,
    };
    Laid {
        paper,
        pieces,
        shadow,
    }
}

/// 0 below `a`, 1 above `b`, smooth between.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
