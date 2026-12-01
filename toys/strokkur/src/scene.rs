//! Where the camera stands and what never moves: the view from the rope on the slope south of Strokkur, looking
//! north across its pool at a winter dusk, Laugarfjall's low dome to the west, the field's other springs
//! steaming. The sky is cut as Ōfuji cut his seas: bands of cellophane laid over one another, each reaching
//! higher, so the sky deepens where more sheets lie (the restorers of Kujira describe his waves so). Ground is
//! ochre and rust cellophane, the sinter apron paraffin paper; the rope and its posts black card.

use crate::cut::{ell, outline, Cuts, Mat, Rng};

/// The camera: metres in the world (x east-ish to the right, y up, z away north; the pipe's mouth at the
/// origin) to px on the glass.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub f: f32,
    pub cx: f32,
    pub cy: f32,
    pub eye: f32,
    pub back: f32,
    pub size: [f32; 2],
}

impl Camera {
    pub fn new(w: f32, h: f32) -> Camera {
        Camera {
            f: (1.067 * w).min(0.49 * h),
            cx: w * 0.5,
            cy: h * 0.6,
            eye: 3.8,
            back: 12.5,
            size: [w, h],
        }
    }
    /// A point in the world, on the glass.
    pub fn at(&self, p: [f32; 3]) -> [f32; 2] {
        let z = (p[2] + self.back).max(0.5);
        [
            self.cx + self.f * p[0] / z,
            self.cy - self.f * (p[1] - self.eye) / z,
        ]
    }
    /// px a metre at depth `z`.
    pub fn scale(&self, z: f32) -> f32 {
        self.f / (z + self.back).max(0.5)
    }
    /// Where on the ground (y = 0) a point on the glass is, if it is below the horizon.
    pub fn ground(&self, q: [f32; 2]) -> Option<[f32; 2]> {
        let dy = q[1] - self.cy;
        if dy <= 1.0 {
            return None;
        }
        let z = self.f * self.eye / dy;
        Some([(q[0] - self.cx) * z / self.f, z - self.back])
    }
}

// the cellophane of the dusk
pub const AMBER: [f32; 3] = [1.0, 0.86, 0.6];
const ROSE: [f32; 3] = [1.0, 0.8, 0.82];
const VIOLET: [f32; 3] = [0.82, 0.76, 1.0];
const BLUE: [f32; 3] = [0.7, 0.8, 1.0];
const OCHRE: [f32; 3] = [0.86, 0.66, 0.42];
/// the runoff's mats of heat-loving bacteria, orange-brown where the warm water runs
const RUST: [f32; 3] = [0.98, 0.76, 0.56];
const OLIVE: [f32; 3] = [0.55, 0.62, 0.42];
const UMBER: [f32; 3] = [0.62, 0.5, 0.42];

/// A band of the sky: from its cut lower edge (`y` px, waving) up past the top of the glass.
fn band(cuts: &mut Cuts, w: f32, y: f32, wave: f32, m: &Mat, rng: &mut Rng, seed: f32) {
    let n = 24;
    let ph = rng.f() * 6.0;
    let cols: Vec<[f32; 3]> = (0..=n)
        .map(|k| {
            let x = -30.0 + (w + 60.0) * k as f32 / n as f32;
            [
                x,
                y + wave * ((x / w * 5.0 + ph).sin() * 0.7 + rng.s() * 0.3),
                -40.0,
            ]
        })
        .collect();
    cuts.curtain(&cols, m, seed);
}

/// The ground's strip from its far edge `y0` (px) down past the glass's foot.
#[allow(clippy::too_many_arguments)] // a strip is its edge, its wave, its stuff and its cut, on a glass of a size
fn strip(cuts: &mut Cuts, w: f32, h: f32, y0: f32, wave: f32, m: &Mat, rng: &mut Rng, seed: f32) {
    let n = 20;
    let ph = rng.f() * 6.0;
    let cols: Vec<[f32; 3]> = (0..=n)
        .map(|k| {
            let x = -30.0 + (w + 60.0) * k as f32 / n as f32;
            [
                x,
                y0 + wave * ((x / w * 4.0 + ph).sin() * 0.6 + rng.s() * 0.4),
                h + 40.0,
            ]
        })
        .collect();
    cuts.curtain(&cols, m, seed);
}

/// The ground's sheet from its far edge `y0` (px) down past the glass's foot, with the pool cut out of it.
fn holed_strip(c: &mut Cuts, cam: &Camera, y0: f32, wave: f32, m: &Mat, rng: &mut Rng, seed: f32) {
    let (w, h) = (cam.size[0], cam.size[1]);
    let ph = rng.f() * 6.0;
    let o = cam.at([0.0, 0.0, 0.0]);
    // the sheet's edge, round: its cut top, then down the right side, along the bottom and up the left
    let mut edge: Vec<[f32; 2]> = Vec::new();
    let n = 40;
    for k in 0..=n {
        let x = -30.0 + (w + 60.0) * k as f32 / n as f32;
        edge.push([
            x,
            y0 + wave * ((x / w * 4.0 + ph).sin() * 0.6 + rng.s() * 0.4),
        ]);
    }
    for k in 1..=8 {
        edge.push([w + 30.0, y0 + (h + 40.0 - y0) * k as f32 / 8.0]);
    }
    for k in 1..=10 {
        edge.push([w + 30.0 - (w + 60.0) * k as f32 / 10.0, h + 40.0]);
    }
    for k in 1..8 {
        edge.push([-30.0, h + 40.0 - (h + 40.0 - y0) * k as f32 / 8.0]);
    }
    // the hole: the basin's brim, a little over (m), at the same angles seen from the pool's middle
    let inner: Vec<[f32; 2]> = edge
        .iter()
        .map(|p| {
            let a = (p[1] - o[1]).atan2(p[0] - o[0]);
            basin_at(cam, a)
        })
        .collect();
    c.holed(&inner, &edge, m, seed);
}

/// The point of the basin's brim seen at angle `a` (screen) from the pool's middle.
pub fn basin_at(cam: &Camera, a: f32) -> [f32; 2] {
    let o = cam.at([0.0, 0.0, 0.0]);
    let r = crate::water::POOL_R + 0.25;
    let rx = cam.at([r, 0.0, 0.0])[0] - o[0];
    let near = cam.at([0.0, 0.0, -r])[1] - o[1];
    let far = o[1] - cam.at([0.0, 0.0, r])[1];
    let ry = if a.sin() > 0.0 { near } else { far };
    [o[0] + rx * a.cos(), o[1] + ry * a.sin()]
}

/// A low hill's silhouette on the horizon: from `x0` to `x1`, `peak` px high at `at` (0..1 along).
#[allow(clippy::too_many_arguments)] // a hill is its ends, its peak and where it is, its stuff and its cut
fn hill(
    cuts: &mut Cuts,
    cam: &Camera,
    x0: f32,
    x1: f32,
    peak: f32,
    at: f32,
    m: &Mat,
    rng: &mut Rng,
    seed: f32,
) {
    let n = 24;
    let base = cam.cy + 6.0;
    let cols: Vec<[f32; 3]> = (0..=n)
        .map(|k| {
            let u = k as f32 / n as f32;
            let x = x0 + (x1 - x0) * u;
            let d = if u < at {
                u / at
            } else {
                (1.0 - u) / (1.0 - at)
            };
            let hgt =
                peak * (d * std::f32::consts::FRAC_PI_2).sin().powf(0.8) * (1.0 + 0.05 * rng.s());
            [x, base - hgt, base]
        })
        .collect();
    cuts.curtain(&cols, m, seed);
}

/// The pieces that never move. Cut once; laid on every frame.
pub fn backdrop(cam: &Camera, ppp: f32) -> Cuts {
    let mut c = Cuts::default();
    let mut rng = Rng::new(1952);
    sky(&mut c, cam, &mut rng);
    cloud(&mut c, cam, ppp);
    hills(&mut c, cam, &mut rng);
    field(&mut c, cam, &mut rng);
    apron(&mut c, cam, &mut rng);
    rope(&mut c, cam, ppp);
    c
}

/// The sky: amber at the horizon, then rose, violet and blue over it, each band reaching higher.
fn sky(c: &mut Cuts, cam: &Camera, rng: &mut Rng) {
    let (w, h, cy) = (cam.size[0], cam.size[1], cam.cy);
    band(c, w, cy + 4.0, 0.0, &Mat::cello(AMBER), rng, 1.0);
    // (how far above the horizon, as a share of the glass; how ragged its edge; its colour)
    let bands = [
        (0.07, 0.012, ROSE),
        (0.17, 0.018, VIOLET),
        (0.3, 0.02, BLUE),
        (0.44, 0.025, BLUE),
        (0.53, 0.02, VIOLET),
    ];
    for (k, (up, rag, col)) in bands.into_iter().enumerate() {
        band(
            c,
            w,
            cy - up * h,
            rag * h,
            &Mat::cello(col),
            rng,
            2.0 + k as f32,
        );
    }
}

/// A thin long cloud low over the hills, lit from beneath: paraffin with rose.
fn cloud(c: &mut Cuts, cam: &Camera, ppp: f32) {
    let (w, h) = (cam.size[0], cam.size[1]);
    let y = cam.cy - 0.05 * h;
    let line: Vec<[f32; 2]> = (0..9)
        .map(|k| {
            [
                w * (0.45 + 0.07 * k as f32),
                y - (k as f32 - 4.0).powi(2) * 0.6 * ppp,
            ]
        })
        .collect();
    let half: Vec<[f32; 2]> = (0..9)
        .map(|k| {
            let s = 1.0 - ((k as f32 - 4.0) / 4.5).powi(2);
            [3.0 * ppp * s, 2.0 * ppp * s]
        })
        .collect();
    c.ribbon(&line, &half, &Mat::wax([0.98, 0.92, 0.92]), 7.0);
}

/// Laugarfjall to the west, a lower ridge to the east, and far fells between.
fn hills(c: &mut Cuts, cam: &Camera, rng: &mut Rng) {
    let (w, h) = (cam.size[0], cam.size[1]);
    // (from, to, as shares of the glass's width; height as a share of its height; where the top is; colour)
    let hills = [
        (-0.1, 0.62, 0.075, 0.35, VIOLET),
        (-0.12, 0.5, 0.06, 0.4, OLIVE),
        (-0.12, 0.42, 0.05, 0.42, UMBER),
        (0.48, 1.15, 0.03, 0.6, OLIVE),
        (0.55, 1.15, 0.02, 0.55, UMBER),
    ];
    for (k, (a, b, tall, top, col)) in hills.into_iter().enumerate() {
        hill(
            c,
            cam,
            a * w,
            b * w,
            tall * h,
            top,
            &Mat::cello(col),
            rng,
            8.0 + k as f32,
        );
    }
}

/// The field: ochre, browner toward us, rust where the springs' water runs (the sheets that would lie under
/// the pool have it cut out of them, so its water is blue on bare light).
fn field(c: &mut Cuts, cam: &Camera, rng: &mut Rng) {
    let (w, h, cy) = (cam.size[0], cam.size[1], cam.cy);
    holed_strip(c, cam, cy + 2.0, 0.0, &Mat::cello(OCHRE), rng, 13.0);
    holed_strip(
        c,
        cam,
        cy + 0.035 * h,
        0.006 * h,
        &Mat::cello(UMBER).paler(0.25),
        rng,
        14.0,
    );
    strip(
        c,
        w,
        h,
        cy + 0.2 * h,
        0.01 * h,
        &Mat::cello(UMBER),
        rng,
        15.0,
    );
    strip(
        c,
        w,
        h,
        cy + 0.33 * h,
        0.012 * h,
        &Mat::cello(VIOLET),
        rng,
        16.0,
    );
}

/// The sinter round the pool: grey-white paraffin, with rust runnels where the overflow goes.
fn apron(c: &mut Cuts, cam: &Camera, rng: &mut Rng) {
    let centre = cam.at([0.0, 0.0, 0.0]);
    for (k, (r, m)) in [
        (9.5, Mat::cello([1.0, 0.97, 0.9])),
        (6.6, Mat::cello([0.97, 0.96, 0.93])),
        (4.6, Mat::wax([0.98, 0.97, 0.95]).paler(0.75)),
    ]
    .into_iter()
    .enumerate()
    {
        let rim = ground_outline(cam, [0.4 * k as f32, 0.0], r, 26, rng, 0.35);
        c.fan(centre, &rim, &m, 20.0 + k as f32, 0.0);
    }
    // runnels toward us and to the east
    for k in 0..4 {
        let a0 = -1.9 + k as f32 * 0.35 + rng.s() * 0.1;
        let pts: Vec<([f32; 2], f32)> = (0..8)
            .map(|j| {
                let d = 4.2 + j as f32 * 1.4;
                let a = a0 + 0.06 * (j as f32 * 1.3 + k as f32).sin();
                let z = d * a.sin();
                (cam.at([d * a.cos(), 0.0, z]), z)
            })
            .collect();
        let line: Vec<[f32; 2]> = pts.iter().map(|p| p.0).collect();
        let half: Vec<[f32; 2]> = pts
            .iter()
            .enumerate()
            .map(|(j, p)| {
                let wv = (0.35 - j as f32 * 0.03) * cam.scale(p.1) * 0.3;
                [wv, wv]
            })
            .collect();
        c.ribbon(&line, &half, &Mat::cello(RUST), 30.0 + k as f32);
        // the water in it, a wet glint of paraffin down its middle
        let wet: Vec<[f32; 2]> = half.iter().map(|h| [h[0] * 0.3, h[1] * 0.3]).collect();
        c.ribbon(
            &line,
            &wet,
            &Mat::wax([1.0, 0.98, 0.95]).paler(0.4),
            34.0 + k as f32,
        );
    }
}

/// An outline on the ground round `o` (m), radius `r` (m), as seen.
pub fn ground_outline(
    cam: &Camera,
    o: [f32; 2],
    r: f32,
    n: usize,
    rng: &mut Rng,
    rough: f32,
) -> Vec<[f32; 2]> {
    let ph = rng.f() * 6.0;
    (0..n)
        .map(|k| {
            let a = (k as f32 + rng.s() * 0.3) / n as f32 * std::f32::consts::TAU;
            let rr = r
                * (1.0
                    + rough * 0.25 * ((a * 3.0 + ph).sin() + 0.5 * (a * 5.0 + ph * 2.0).sin())
                    + rng.s() * 0.03);
            let [x, z] = ell(rr, rr, a);
            cam.at([o[0] + x, 0.0, o[1] + z])
        })
        .collect()
}

/// The rope that keeps people back, sagging between its posts: black card on the plate nearest the lens, so
/// a little out of focus.
fn rope(c: &mut Cuts, cam: &Camera, ppp: f32) {
    let z = -6.4;
    let posts: Vec<f32> = (-4..=4).map(|k| k as f32 * 2.4).collect();
    let card = Mat::card().soft(2.0);
    for (k, &x) in posts.iter().enumerate() {
        let a = cam.at([x, 0.0, z]);
        let b = cam.at([x, 0.95, z]);
        let wv = 0.05 * cam.scale(z);
        c.ribbon(&[a, b], &[[wv, wv], [wv, wv]], &card, 40.0 + k as f32);
        if k + 1 < posts.len() {
            let x1 = posts[k + 1];
            let line: Vec<[f32; 2]> = (0..7)
                .map(|j| {
                    let u = j as f32 / 6.0;
                    let sag = 0.14 * (1.0 - (2.0 * u - 1.0).powi(2));
                    cam.at([x + (x1 - x) * u, 0.86 - sag, z])
                })
                .collect();
            let t = 1.5 * ppp;
            c.ribbon(&line, &[[t, t]; 7], &card, 50.0 + k as f32);
        }
    }
}

/// A spring of the field away off, steaming: a small pool and its own wisp (the wisp is drawn with the steam).
pub fn far_springs() -> [[f32; 3]; 3] {
    [[-38.0, 0.0, 95.0], [-24.0, 0.0, 140.0], [30.0, 0.0, 120.0]]
}

/// A small spring's pool: a fan of pale blue-green.
pub fn far_pool(c: &mut Cuts, cam: &Camera, at: [f32; 3], rng: &mut Rng) {
    let s = cam.scale(at[2]);
    let p = cam.at(at);
    let rim = outline(p, 12, 0.0, rng, 0.5, |a| ell(2.2 * s, 0.6 * s, a));
    c.fan(p, &rim, &Mat::cello([0.7, 0.9, 0.9]), 60.0, 0.0);
}
