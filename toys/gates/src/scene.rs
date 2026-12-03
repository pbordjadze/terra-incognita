//! What lies on the stand for one frame: the engraved sky (the background, laid once), the sun and the
//! night's stars behind the ridge, the ridge with its stones, the nearer hills, the terrace with the cross
//! of Bete Giyorgis in its pit; then the dawns already gone marked along the ridge, the clouds, and what
//! they let out. Every piece is laid in pixels from the layout (`Layout`), which maps the sky's degrees
//! onto the screen.

use crate::cut::{bar, ellipse, hash, Kind, Look, Stand};
use crate::sky::{Ridge, Season, GATES};
use crate::weather::{Store, Weather};

/// The azimuths across the screen's width (the sunrise's whole walk, with room either side).
pub const AZ_SPAN: f64 = 64.0;
pub const AZ_MID: f64 = 92.0;
/// How much taller than true the heights are drawn (the ridge's relief and the sun's climb).
pub const TALL: f64 = 1.5;

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// Pixels a degree of azimuth and of altitude.
    pub kx: f32,
    pub ky: f32,
    /// The level's row (altitude 0), pixels.
    pub y0: f32,
}

impl Layout {
    pub fn of(w: f32, h: f32, ppp: f32) -> Layout {
        let (w, h) = (w.max(1.0), h.max(1.0));
        let kx = (w / AZ_SPAN as f32).min(h / 70.0);
        let ky = kx * TALL as f32;
        Layout {
            w,
            h,
            ppp: ppp.max(0.1),
            kx,
            ky,
            y0: 0.5 * h + 10.0 * ky,
        }
    }
    /// A place in the sky (degrees) on the stand (pixels).
    pub fn px(&self, az: f64, alt: f64) -> [f32; 2] {
        [
            self.w * 0.5 + ((az - AZ_MID) as f32) * self.kx,
            self.y0 - alt as f32 * self.ky,
        ]
    }
    /// The azimuth under a column of the screen (pixels).
    pub fn az(&self, x: f32) -> f64 {
        AZ_MID + ((x - self.w * 0.5) / self.kx) as f64
    }
    /// The ridge's row under column `x` (pixels).
    pub fn ridge_y(&self, ridge: &Ridge, x: f32) -> f32 {
        self.px(0.0, ridge.at(self.az(x)))[1]
    }
    /// The row where the near hills begin (pixels): a little under the ridge's lowest point on screen.
    pub fn foot(&self) -> f32 {
        self.y0 - 6.0 * self.ky + 26.0 * self.ppp
    }
    /// The church's roof: its centre and half-width (pixels).
    pub fn church(&self) -> ([f32; 2], f32) {
        let r = (self.w * 0.17).min(self.h * 0.085);
        ([self.w * 0.5, self.h - 1.15 * r - 40.0 * self.ppp], r)
    }
}

pub fn season_wash(s: Season) -> [f32; 3] {
    match s {
        Season::Rains => [0.62, 0.8, 0.5],
        Season::Short => [0.84, 0.82, 0.56],
        Season::Dry => [0.93, 0.76, 0.5],
    }
}

/// The background: the ruled sky, laid once a size.
pub fn back(st: &mut Stand, at: &Layout) {
    let (w, h) = (at.w, at.h);
    let sky = [
        [-4.0, -4.0],
        [w + 4.0, -4.0],
        [w + 4.0, h + 4.0],
        [-4.0, h + 4.0],
    ];
    let look = Look::new(Kind::Sky, 0.42, [0.5, 0.6, 0.86], 0.7, 2.0).down(
        0.0,
        at.y0 - 8.0 * at.ky,
        0.12,
        [1.0, 0.82, 0.6],
    );
    st.flat(&sky, [0.0, 0.0], 0.0, look);
    // the plate's own clouds, engraved into the backdrop: long low banks, lighter than the sky's ruling
    for (i, (u, v, len)) in [
        (0.18f32, 0.16f32, 0.5f32),
        (0.78, 0.27, 0.6),
        (0.4, 0.37, 0.45),
    ]
    .iter()
    .enumerate()
    {
        let c = [u * w, v * at.y0];
        let rx = len * w * 0.5;
        let ry = rx * 0.16;
        let bank: Vec<[f32; 2]> = (0..36)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / 36.0;
                let bump = 1.0
                    + 0.22 * (4.0 * a + i as f32).sin()
                    + 0.12 * (7.0 * a + 2.0 * i as f32).sin();
                let down = if a.sin() > 0.0 { 0.4 } else { 1.0 };
                [c[0] + rx * a.cos(), c[1] + ry * bump * a.sin() * down]
            })
            .collect();
        let tone = 0.12 + 0.06 * i as f32;
        st.flat(
            &bank,
            c,
            0.0,
            Look::new(Kind::Cloud, tone, [1.0, 0.94, 0.86], 0.35, 12.0 + i as f32).down(
                c[1] - ry,
                c[1] + ry * 0.4,
                tone + 0.25,
                [0.85, 0.82, 0.86],
            ),
        );
    }
}

fn marker(st: &mut Stand, at: &Layout, k: usize, foot: [f32; 2]) {
    let p = at.ppp * 1.5;
    let look = Look::new(Kind::Hills, 0.8, [0.55, 0.5, 0.42], 0.4, 30.0 + k as f32);
    match k % 3 {
        // a juniper: a dark flame of foliage on a short trunk
        0 => {
            let (x, y) = (foot[0], foot[1]);
            st.piece(
                &bar([x, y + 2.0 * p], [x, y - 5.0 * p], 1.6 * p),
                foot,
                0.0,
                look,
            );
            let crown: Vec<[f32; 2]> = (0..14)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 14.0;
                    let r = (3.4 + 0.9 * hash(k as f32, i as f32)) * p;
                    [x + r * a.cos() * 0.8, y - 11.0 * p + r * 2.0 * a.sin()]
                })
                .collect();
            st.piece(
                &crown,
                foot,
                0.0,
                Look::new(Kind::Leaves, 0.85, [0.35, 0.45, 0.3], 0.5, 40.0 + k as f32),
            );
        }
        // a cairn: three stones piled
        1 => {
            for (j, (dy, r)) in [(1.5, 3.6), (-3.2, 2.8), (-7.0, 2.0)].iter().enumerate() {
                let c = [foot[0] + (j as f32 - 1.0) * 0.6 * p, foot[1] + dy * p];
                st.piece(
                    &ellipse(c, [r * p * 1.2, r * p * 0.8], 9, j as f32),
                    c,
                    0.0,
                    look,
                );
            }
        }
        // a standing stone
        _ => {
            let (x, y) = (foot[0], foot[1]);
            let s = [
                [x - 2.6 * p, y + 2.0 * p],
                [x + 2.4 * p, y + 2.0 * p],
                [x + 1.7 * p, y - 10.0 * p],
                [x - 0.6 * p, y - 12.5 * p],
                [x - 2.0 * p, y - 9.0 * p],
            ];
            st.piece(&s, foot, 0.0, look);
        }
    }
}

/// The ridge, its marks and everything in front of it: laid once a size, season and switch setting.
pub fn front(
    st: &mut Stand,
    at: &Layout,
    ridge: &Ridge,
    marks: Option<&[f64; GATES + 1]>,
    season: Season,
) {
    let (w, h, p) = (at.w, at.h, at.ppp);
    let green = season_wash(season);
    // the ridge: its line from the data, a few points a degree
    let mut out = Vec::with_capacity(300);
    let n = 260;
    for i in 0..=n {
        let x = -6.0 + (w + 12.0) * i as f32 / n as f32;
        out.push([x, at.ridge_y(ridge, x)]);
    }
    let foot = at.foot() + 60.0 * p;
    out.push([w + 6.0, foot]);
    out.push([-6.0, foot]);
    let top = at.y0 - 12.5 * at.ky;
    st.piece(
        &out,
        [0.0, 0.0],
        0.0,
        Look::new(Kind::Hills, 0.22, green, 0.7, 5.0).down(
            top,
            foot,
            0.5,
            [green[0] * 0.8, green[1] * 0.8, green[2] * 0.75],
        ),
    );
    if let Some(marks) = marks {
        for (k, &az) in marks.iter().enumerate() {
            let x = at.px(az, 0.0)[0];
            marker(st, at, k, [x, at.ridge_y(ridge, x) + 1.0 * p]);
        }
    }
    // the nearer hills: a softer line, darker
    let y1 = at.foot();
    let mut hill = Vec::with_capacity(80);
    for i in 0..=60 {
        let x = -6.0 + (w + 12.0) * i as f32 / 60.0;
        let u = x / w;
        let y = y1 + (14.0 * (u * 5.1 + 0.7).sin() + 8.0 * (u * 11.3).sin() + 22.0 * u) * p;
        hill.push([x, y]);
    }
    hill.push([w + 6.0, h + 6.0]);
    hill.push([-6.0, h + 6.0]);
    st.piece(
        &hill,
        [0.0, 0.0],
        0.0,
        Look::new(Kind::Hills, 0.32, green, 0.7, 9.0).down(
            y1,
            h,
            0.62,
            [green[0] * 0.75, green[1] * 0.72, green[2] * 0.7],
        ),
    );
    // round stone houses with thatched cones on the near slope
    for (i, (u, s)) in [(0.12f32, 1.0f32), (0.22, 0.8), (0.8, 0.9), (0.9, 1.1)]
        .iter()
        .enumerate()
    {
        let x = u * w;
        let y = y1 + (40.0 + 14.0 * hash(i as f32, 2.0)) * p + 22.0 * u * p;
        house(st, [x, y], 11.0 * s * p, i as f32);
    }
    terrace(st, at, green);
}

fn house(st: &mut Stand, foot: [f32; 2], r: f32, seed: f32) {
    let wall = [
        [foot[0] - r, foot[1]],
        [foot[0] + r, foot[1]],
        [foot[0] + r, foot[1] - 1.1 * r],
        [foot[0] - r, foot[1] - 1.1 * r],
    ];
    st.piece(
        &wall,
        foot,
        0.0,
        Look::new(Kind::Stone, 0.4, [0.85, 0.66, 0.52], 0.5, 60.0 + seed),
    );
    let roof = [
        [foot[0] - 1.35 * r, foot[1] - 1.0 * r],
        [foot[0] + 1.35 * r, foot[1] - 1.0 * r],
        [foot[0] + 0.1 * r, foot[1] - 2.5 * r],
        [foot[0] - 0.1 * r, foot[1] - 2.5 * r],
    ];
    st.piece(
        &roof,
        foot,
        0.45,
        Look::new(Kind::Lines, 0.55, [0.88, 0.76, 0.48], 0.55, 70.0 + seed),
    );
}

/// The rock terrace by the church, the pit cut round it, and the church's cross-shaped roof seen from
/// above and to the west: three crosses one within another, stepped.
fn terrace(st: &mut Stand, at: &Layout, green: [f32; 3]) {
    let (w, h, p) = (at.w, at.h, at.ppp);
    let (c, r) = at.church();
    let rock = [
        [-6.0, c[1] - 1.5 * r],
        [w * 0.3, c[1] - 1.75 * r],
        [w * 0.7, c[1] - 1.7 * r],
        [w + 6.0, c[1] - 1.45 * r],
        [w + 6.0, h + 6.0],
        [-6.0, h + 6.0],
    ];
    let rose = [0.9, 0.66, 0.52];
    st.piece(
        &rock,
        [0.0, 0.0],
        0.0,
        Look::new(Kind::Hills, 0.14, rose, 0.65, 80.0).down(
            c[1] - 1.7 * r,
            h,
            0.34,
            [0.84, 0.58, 0.48],
        ),
    );
    // grass along the rock's edge
    let tuft: Vec<[f32; 2]> = (0..=24)
        .map(|i| {
            let x = -6.0 + (w + 12.0) * i as f32 / 24.0;
            let y = c[1] - 1.62 * r - (3.0 + 4.0 * hash(i as f32, 9.0)) * p;
            [x, y]
        })
        .chain([[w + 6.0, c[1] - 1.4 * r], [-6.0, c[1] - 1.45 * r]])
        .collect();
    st.flat(
        &tuft,
        [0.0, 0.0],
        0.0,
        Look::new(Kind::Lines, 0.45, green, 0.5, 85.0),
    );
    // the pit: a square trench cut down round the church, seen steeply from its rim: the far wall lit, the
    // floor in shade
    let squash = 0.8;
    let depth = 0.34 * r;
    let (pw, ph) = (1.4 * r, 1.4 * r * squash);
    let pit = [
        [c[0] - pw, c[1] - ph],
        [c[0] + pw, c[1] - ph],
        [c[0] + pw, c[1] + ph],
        [c[0] - pw, c[1] + ph],
    ];
    st.flat(
        &pit,
        c,
        0.0,
        Look::new(Kind::Hills, 0.62, [0.6, 0.44, 0.4], 0.55, 90.0),
    );
    let wall = [
        [c[0] - pw, c[1] - ph],
        [c[0] + pw, c[1] - ph],
        [c[0] + pw, c[1] - ph + depth * 1.6],
        [c[0] - pw, c[1] - ph + depth * 1.6],
    ];
    st.flat(
        &wall,
        c,
        0.0,
        Look::new(Kind::Stone, 0.25, rose, 0.6, 89.0).down(
            c[1] - ph,
            c[1] - ph + depth * 1.6,
            0.5,
            [0.72, 0.5, 0.44],
        ),
    );
    // the church: a cross-shaped block standing in the pit, its near faces in shade, the crosses on its
    // roof cut as pieces one on another
    let roof0 = cross([c[0], c[1] - depth * 0.5], r, 0.42, squash);
    faces(
        st,
        &roof0,
        depth,
        Look::new(Kind::Hills, 0.5, [0.8, 0.52, 0.44], 0.6, 91.0),
    );
    for (k, (s, tone)) in [(1.0f32, 0.16f32), (0.72, 0.1), (0.46, 0.05)]
        .iter()
        .enumerate()
    {
        let roof = cross([c[0], c[1] - depth * 0.5], r * s, 0.42, squash);
        let look = Look::new(
            Kind::Hills,
            *tone,
            [0.98, 0.78, 0.62],
            0.55,
            92.0 + k as f32,
        );
        if k == 0 {
            st.flat(&roof, c, 0.0, look);
        } else {
            st.piece(&roof, c, 0.0, look);
        }
    }
}

/// The faces of a block whose top is `top` (pixels), `depth` tall, that the eye above and in front sees:
/// those whose edge faces down the screen.
fn faces(st: &mut Stand, top: &[[f32; 2]], depth: f32, look: Look) {
    let n = top.len() as f32;
    let mid = top
        .iter()
        .fold([0.0, 0.0], |m, q| [m[0] + q[0] / n, m[1] + q[1] / n]);
    for i in 0..top.len() {
        let (a, b) = (top[i], top[(i + 1) % top.len()]);
        let e = [b[0] - a[0], b[1] - a[1]];
        let mut nrm = [e[1], -e[0]];
        let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        if (m[0] - mid[0]) * nrm[0] + (m[1] - mid[1]) * nrm[1] < 0.0 {
            nrm = [-nrm[0], -nrm[1]];
        }
        if nrm[1] > 0.1 * (nrm[0].abs() + nrm[1].abs()) {
            let q = [a, b, [b[0], b[1] + depth], [a[0], a[1] + depth]];
            st.flat(&q, a, 0.0, look);
        }
    }
}

/// A Greek cross `r` from its middle to an arm's end, arms `arm` of `r` wide, squashed to `squash` high.
fn cross(c: [f32; 2], r: f32, arm: f32, squash: f32) -> Vec<[f32; 2]> {
    let a = arm * r * 0.5;
    let pts = [
        [-a, -r],
        [a, -r],
        [a, -a],
        [r, -a],
        [r, a],
        [a, a],
        [a, r],
        [-a, r],
        [-a, a],
        [-r, a],
        [-r, -a],
        [-a, -a],
    ];
    pts.iter()
        .map(|q| [c[0] + q[0], c[1] + q[1] * squash])
        .collect()
}

/// The sun's disc and its rays, centred on `c` (pixels), `r` its radius; `turn` sets the rays.
pub fn sun(st: &mut Stand, c: [f32; 2], r: f32, turn: f32) {
    let rays = 14;
    for i in 0..rays {
        let a = turn + std::f32::consts::TAU * i as f32 / rays as f32;
        let long = if i % 2 == 0 { 1.9 } else { 1.55 };
        let (s, co) = a.sin_cos();
        let tri = [
            [
                c[0] + co * r * 1.08 - s * r * 0.13,
                c[1] + s * r * 1.08 + co * r * 0.13,
            ],
            [c[0] + co * r * long, c[1] + s * r * long],
            [
                c[0] + co * r * 1.08 + s * r * 0.13,
                c[1] + s * r * 1.08 - co * r * 0.13,
            ],
        ];
        st.flat(
            &tri,
            c,
            a,
            Look::new(Kind::Lines, 0.3, [1.0, 0.72, 0.25], 0.8, 100.0 + i as f32),
        );
    }
    st.piece(
        &ellipse(c, [r, r], 28, turn),
        c,
        0.0,
        Look::new(Kind::Sun, 0.36, [1.0, 0.42, 0.2], 0.85, 120.0),
    );
}

/// A small four-pointed star cut from white card.
pub fn star(st: &mut Stand, c: [f32; 2], r: f32, alpha: f32, wash: [f32; 3], seed: f32) {
    let pts: Vec<[f32; 2]> = (0..8)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 8.0 + 0.2 * hash(seed, 1.0);
            let k = if i % 2 == 0 { r } else { r * 0.36 };
            [c[0] + k * a.cos(), c[1] + k * a.sin()]
        })
        .collect();
    st.flat(
        &pts,
        c,
        0.0,
        Look::new(Kind::Stipple, 0.25, wash, 0.7, seed).alpha(alpha),
    );
}

/// The clouds, their doors and what comes out of them; then the rain, the hail and the wind.
pub fn weather(st: &mut Stand, at: &Layout, wx: &Weather, frame: i64) {
    clouds(st, at, wx, frame);
    falling(st, at, wx);
    gusts(st, at, wx);
}

fn clouds(st: &mut Stand, at: &Layout, wx: &Weather, frame: i64) {
    let p = at.ppp;
    let f = frame as f32;
    for c in &wx.clouds {
        let g = c.grown();
        if g <= 0.0 {
            continue;
        }
        let ctr = [c.x * p, c.y * p];
        let r = c.r * p * (0.3 + 0.7 * g);
        let fade = 1.0 - ((c.age - c.pours - 3.0) / 3.0).clamp(0.0, 1.0);
        let wash = match c.store {
            Store::Rain => [0.72, 0.76, 0.86],
            Store::Hail => [0.86, 0.88, 0.96],
            Store::Wind => [0.92, 0.86, 0.74],
        };
        let outline: Vec<[f32; 2]> = (0..40)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / 40.0;
                let bump = 0.66
                    + 0.16 * (3.0 * a + c.seed).sin()
                    + 0.1 * (5.0 * a + 2.0 * c.seed).sin()
                    + 0.05 * (9.0 * a + c.seed + f * 0.02).sin();
                let down = if a.sin() > 0.0 { 0.45 } else { 1.0 };
                [
                    ctr[0] + r * 1.25 * bump * a.cos(),
                    ctr[1] + r * bump * a.sin() * down,
                ]
            })
            .collect();
        let look = Look::new(Kind::Cloud, 0.15, wash, 0.5, c.seed)
            .down(
                ctr[1] - r,
                ctr[1] + 0.4 * r,
                0.6,
                [wash[0] * 0.8, wash[1] * 0.8, wash[2] * 0.85],
            )
            .alpha(fade);
        // the store's inside, dark, between the doors
        let open = c.open();
        let base = ctr[1] + 0.3 * r;
        if open > 0.02 {
            let gap = 0.34 * r;
            st.flat(
                &ellipse([ctr[0], base], [gap, 0.1 * r + 0.08 * r * open], 12, 0.0),
                ctr,
                0.0,
                Look::new(Kind::Black, 1.0, [0.0; 3], 0.0, c.seed).alpha(0.9 * fade),
            );
        }
        st.piece(&outline, ctr, 0.0, look);
        if open > 0.02 {
            let gap = 0.34 * r;
            for side in [-1.0f32, 1.0] {
                let hinge = [ctr[0] + side * gap, base];
                let ang = open * 1.25;
                let (s, co) = ang.sin_cos();
                let tip = [hinge[0] - side * gap * co, hinge[1] + gap * s];
                st.piece(&bar(hinge, tip, 0.12 * r), hinge, 0.0, look.alpha(fade));
            }
        }
    }
}

fn falling(st: &mut Stand, at: &Layout, wx: &Weather) {
    let p = at.ppp;
    let slant = wx.wind_dir * wx.wind * 0.12;
    for (i, d) in wx.drops.iter().enumerate() {
        let a = [d.x * p, d.y * p];
        let b = [a[0] - slant * 22.0 * p, a[1] - 22.0 * p];
        st.flat(
            &bar(a, b, 1.3 * p),
            a,
            0.0,
            Look::new(
                Kind::Lines,
                0.75,
                [0.55, 0.65, 0.9],
                0.6,
                200.0 + (i % 7) as f32,
            )
            .alpha(0.75),
        );
    }
    for s in &wx.hail {
        let c = [s.x * p, s.y * p];
        let melt = if s.lying > 0.0 {
            1.0 - (s.lying / 5.0).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let r = s.r * p * (0.5 + 0.5 * melt);
        let pts: Vec<[f32; 2]> = (0..6)
            .map(|i| {
                let a = std::f32::consts::TAU * i as f32 / 6.0;
                let k = r * (0.8 + 0.4 * hash(s.seed, i as f32));
                [c[0] + k * a.cos(), c[1] + k * a.sin()]
            })
            .collect();
        st.piece(
            &pts,
            c,
            0.0,
            Look::new(Kind::Stipple, 0.2, [0.95, 0.97, 1.0], 0.3, s.seed),
        );
    }
}

fn gusts(st: &mut Stand, at: &Layout, wx: &Weather) {
    let p = at.ppp;
    for g in &wx.gusts {
        let life = (g.age / g.life).clamp(0.0, 1.0);
        let alpha = (life * 6.0).min(1.0) * (1.0 - life);
        let y = g.y * p;
        let mut prev = [g.x * p, y];
        for k in 1..=4 {
            let x = g.x * p - wx.wind_dir * g.len * p * k as f32 / 4.0;
            let yy = y + (k as f32 * 1.3 + g.seed).sin() * 3.0 * p;
            let next = [x, yy];
            st.flat(
                &bar(prev, next, 1.1 * p * (1.0 - k as f32 * 0.18)),
                prev,
                0.0,
                Look::new(Kind::Lines, 0.3, [0.9, 0.8, 0.62], 0.6, g.seed + k as f32)
                    .alpha(alpha * 0.85),
            );
            prev = next;
        }
    }
}
