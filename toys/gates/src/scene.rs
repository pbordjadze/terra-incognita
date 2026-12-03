//! What lies on the stand for one frame: the engraved sky (the background, laid once), the sun and the
//! night's stars behind the ridge, the ridge with its stones, the nearer hills, the terrace with the cross
//! of Bete Giyorgis in its pit; then the dawns already gone marked along the ridge, the clouds, and what
//! they let out. Every piece is laid in pixels from the layout (`Layout`), which maps the sky's degrees
//! onto the screen.

use crate::cut::{bar, ellipse, hash, Kind, Look, Stand};
use crate::sky::{Ridge, Season, GATES};
use crate::weather::{Cloud, Store, Weather, MELT};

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
        let r = (self.w * 0.2).min(self.h * 0.1);
        ([self.w * 0.5, self.h - 1.45 * r - 30.0 * self.ppp], r)
    }
}

pub fn season_wash(s: Season) -> [f32; 3] {
    match s {
        Season::Rains => [0.62, 0.8, 0.5],
        Season::Short => [0.84, 0.82, 0.56],
        Season::Dry => [0.93, 0.76, 0.5],
    }
}

/// The background: the sky, laid once a size.
pub fn back(st: &mut Stand, at: &Layout) {
    let (w, h) = (at.w, at.h);
    let sky = [
        [-4.0, -4.0],
        [w + 4.0, -4.0],
        [w + 4.0, h + 4.0],
        [-4.0, h + 4.0],
    ];
    // washed paper, no ruling: the engraved layers stand on it
    let look = Look::new(Kind::Wash, 0.0, [0.5, 0.6, 0.86], 0.7, 2.0).down(
        at.y0 * 0.45,
        at.y0 - 8.0 * at.ky,
        0.2,
        [1.0, 0.82, 0.6],
    );
    // laid in upright strips: one long triangle fan would bend the dawn's colour into a column
    st.contour(&sky, &|_| -4.0, look);
}

/// The plate's own clouds: long low banks (across, down the sky, length, all of the screen).
const BANKS: [(f32, f32, f32); 3] = [(0.18, 0.16, 0.5), (0.78, 0.27, 0.6), (0.4, 0.37, 0.45)];

fn bank_y(at: &Layout, i: usize) -> f32 {
    BANKS[i].1 * at.y0
}

/// Bank `i`, engraved in long lines, lighter than the clouds that come.
fn bank(st: &mut Stand, at: &Layout, i: usize) {
    let (u, _, len) = BANKS[i];
    let c = [u * at.w, bank_y(at, i)];
    let rx = len * at.w * 0.5;
    let ry = rx * 0.16;
    let outline: Vec<[f32; 2]> = (0..36)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 36.0;
            let bump =
                1.0 + 0.22 * (4.0 * a + i as f32).sin() + 0.12 * (7.0 * a + 2.0 * i as f32).sin();
            let down = if a.sin() > 0.0 { 0.4 } else { 1.0 };
            [c[0] + rx * a.cos(), c[1] + ry * bump * a.sin() * down]
        })
        .collect();
    let tone = 0.12 + 0.06 * i as f32;
    st.flat(
        &outline,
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

/// A marker: a tall standing stone set up on the crest, the same kind at each of the seven places, dark
/// against the dawn, with a stone propped at its foot.
fn marker(st: &mut Stand, at: &Layout, k: usize, foot: [f32; 2]) {
    let p = at.ppp * 1.5;
    let (x, y) = (foot[0], foot[1]);
    let lean = (hash(k as f32, 7.0) - 0.5) * 2.0 * p;
    let tall = (19.0 + 3.0 * hash(k as f32, 8.0)) * p;
    let s = [
        [x - 3.2 * p, y + 2.5 * p],
        [x + 3.0 * p, y + 2.5 * p],
        [x + 2.4 * p + lean, y - tall * 0.8],
        [x + 0.6 * p + lean, y - tall],
        [x - 1.6 * p + lean, y - tall * 0.93],
        [x - 2.6 * p, y - tall * 0.5],
    ];
    st.piece(
        &s,
        foot,
        0.0,
        Look::new(Kind::Stone, 0.85, [0.5, 0.46, 0.4], 0.45, 30.0 + k as f32),
    );
    let c = [x + 3.6 * p, y + 1.2 * p];
    st.piece(
        &ellipse(c, [2.6 * p, 1.7 * p], 9, k as f32),
        c,
        0.0,
        Look::new(Kind::Stone, 0.75, [0.55, 0.5, 0.42], 0.45, 37.0 + k as f32),
    );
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
    st.contour(
        &out,
        &|x| at.ridge_y(ridge, x),
        Look::new(Kind::Contour, 0.22, green, 0.7, 5.0).down(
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
    let hill_y = |x: f32| {
        let u = x / w;
        y1 + (14.0 * (u * 5.1 + 0.7).sin() + 8.0 * (u * 11.3).sin() + 22.0 * u) * p
    };
    let mut hill = Vec::with_capacity(80);
    for i in 0..=60 {
        let x = -6.0 + (w + 12.0) * i as f32 / 60.0;
        hill.push([x, hill_y(x)]);
    }
    hill.push([w + 6.0, h + 6.0]);
    hill.push([-6.0, h + 6.0]);
    st.contour(
        &hill,
        &hill_y,
        Look::new(Kind::Contour, 0.32, green, 0.7, 9.0).down(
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
/// The plan's tilt as seen from the trench's rim (the rows are squashed to this), the plan's turn
/// (radians: two faces of each arm show), and the walls' height, all of the cross's reach.
const SQUASH: f32 = 0.5;
const TURN: f32 = 0.45;
const WALL: f32 = 0.62;

/// A point of the church's plan (`r` its reach, x across, y away from the eye) on the stand, `lift`
/// above the rim (in reaches).
fn plan(c: [f32; 2], r: f32, q: [f32; 2], lift: f32) -> [f32; 2] {
    let (s, co) = TURN.sin_cos();
    let (x, y) = (q[0] * co - q[1] * s, q[0] * s + q[1] * co);
    [c[0] + x * r, c[1] + (y * SQUASH - lift) * r]
}

fn terrace(st: &mut Stand, at: &Layout, green: [f32; 3]) {
    let (w, h, p) = (at.w, at.h, at.ppp);
    let (c, r) = at.church();
    let rose = [0.9, 0.66, 0.52];
    // the rock the church is cut down into: the near slope's red tuff, its edge ragged
    let edge = |x: f32| {
        let u = x / w;
        c[1] - 1.5 * r + (9.0 * (u * 7.3 + 1.1).sin() + 5.0 * (u * 17.0).sin()) * p
    };
    let rock: Vec<[f32; 2]> = (0..=40)
        .map(|i| {
            let x = -6.0 + (w + 12.0) * i as f32 / 40.0;
            [x, edge(x)]
        })
        .chain([[w + 6.0, h + 6.0], [-6.0, h + 6.0]])
        .collect();
    let look = Look::new(Kind::Contour, 0.18, rose, 0.65, 80.0);
    st.contour(
        &rock,
        &edge,
        look.down(c[1] - 1.5 * r, h, 0.36, [0.84, 0.58, 0.48]),
    );
    let tuft: Vec<[f32; 2]> = (0..=40)
        .map(|i| {
            let x = -6.0 + (w + 12.0) * i as f32 / 40.0;
            [x, edge(x) - (2.0 + 4.0 * hash(i as f32, 9.0)) * p]
        })
        .chain([[w + 6.0, edge(w) + 4.0 * p], [-6.0, edge(0.0) + 4.0 * p]])
        .collect();
    st.flat(
        &tuft,
        [0.0, 0.0],
        0.0,
        Look::new(Kind::Lines, 0.45, green, 0.5, 85.0),
    );
    // the trench: a square cut down round the church, its floor in shade, its far walls lit
    let pit: Vec<[f32; 2]> = [[-1.5, -1.5], [1.5, -1.5], [1.5, 1.5], [-1.5, 1.5]]
        .iter()
        .map(|&q| plan(c, r, q, 0.0))
        .collect();
    st.flat(
        &pit,
        c,
        0.0,
        Look::new(Kind::Contour, 0.7, [0.55, 0.4, 0.38], 0.6, 90.0),
    );
    let deep = WALL * r;
    let pit_wind = area2(&pit).signum();
    for i in 0..4 {
        let (a, b) = (pit[i], pit[(i + 1) % 4]);
        // a far wall: the inside of an edge whose outside faces away
        if pit_wind * (a[0] - b[0]) < 0.0 {
            let q = [a, b, [b[0], b[1] + deep], [a[0], a[1] + deep]];
            let look = Look::new(Kind::Wash, 0.0, rose, 0.6, 89.0 + i as f32);
            st.piece(
                &q,
                a,
                0.0,
                look.down(
                    a[1].min(b[1]),
                    a[1].max(b[1]) + deep,
                    0.45,
                    [0.72, 0.5, 0.44],
                ),
            );
        }
    }
    church(st, c, r, deep);
    // the trench's near rim, in front of all of it: the lower walls go down out of sight
    // with the plan turned, its corners 3, 2 and 1 are the left, the nearest and the right
    let (l, n, rt) = (pit[3], pit[2], pit[1]);
    let near: Vec<[f32; 2]> = {
        let mut v = vec![[-6.0, l[1]], l];
        v.extend([n, rt]);
        v.extend([[w + 6.0, rt[1]], [w + 6.0, h + 6.0], [-6.0, h + 6.0]]);
        v
    };
    let rim = Look::new(Kind::Contour, 0.2, rose, 0.65, 97.0);
    st.contour(
        &near,
        &|x| rim_y(&[l, n, rt], x),
        rim.down(n[1] - r, h, 0.4, [0.84, 0.58, 0.48]),
    );
}

/// The church: a cross-shaped block standing free in its trench, its roof level with the rim, `deep`
/// pixels of wall under it.
fn church(st: &mut Stand, c: [f32; 2], r: f32, deep: f32) {
    let base: Vec<[f32; 2]> = cross(0.42).iter().map(|&q| plan(c, r, q, 0.0)).collect();
    faces(
        st,
        &base,
        deep,
        Look::new(Kind::Stone, 0.55, [0.8, 0.52, 0.44], 0.6, 91.0),
        true,
    );
    // its roof: three crosses one on another, each a step higher
    for (k, (sz, tone)) in [(1.0f32, 0.18f32), (0.74, 0.1), (0.5, 0.05)]
        .iter()
        .enumerate()
    {
        let lift = 0.07 * k as f32;
        let top: Vec<[f32; 2]> = cross(0.42)
            .iter()
            .map(|&q| plan(c, r, [q[0] * sz, q[1] * sz], lift))
            .collect();
        if k > 0 {
            let side = Look::new(Kind::Stone, 0.45, [0.82, 0.56, 0.46], 0.6, 95.0 + k as f32);
            faces(st, &top, 0.07 * r, side, false);
        }
        let look = Look::new(
            Kind::Hills,
            *tone,
            [0.98, 0.78, 0.62],
            0.55,
            92.0 + k as f32,
        );
        if k == 0 {
            st.flat(&top, c, 0.0, look);
        } else {
            st.piece(&top, c, 0.0, look);
        }
    }
}

/// The near rim's row under column `x`: along the trench's two near edges, level beyond them.
fn rim_y(pts: &[[f32; 2]; 3], x: f32) -> f32 {
    let [a, b, c] = *pts;
    if x <= a[0] {
        a[1]
    } else if x <= b[0] {
        a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]).max(1e-3)
    } else if x <= c[0] {
        b[1] + (c[1] - b[1]) * (x - b[0]) / (c[0] - b[0]).max(1e-3)
    } else {
        c[1]
    }
}

/// The walls under an outline `top` (on the stand), `depth` pixels high, the faces turned towards the
/// eye only, laid far to near; `windows` cuts a dark window in each wide one.
fn faces(st: &mut Stand, top: &[[f32; 2]], depth: f32, look: Look, windows: bool) {
    let n = top.len();
    let wind = area2(top).signum();
    let mut quads: Vec<([f32; 2], [f32; 2])> = (0..n)
        .map(|i| (top[i], top[(i + 1) % n]))
        // facing the eye: the outward normal points down the stand
        .filter(|(a, b)| wind * (a[0] - b[0]) > 0.0)
        .collect();
    quads.sort_by(|p, q| (p.0[1] + p.1[1]).total_cmp(&(q.0[1] + q.1[1])));
    for (i, (a, b)) in quads.iter().enumerate() {
        let (a, b) = (*a, *b);
        // light from the left: faces turned that way are paler
        let shade = if wind * (b[1] - a[1]) < 0.0 {
            0.0
        } else {
            0.22
        };
        let q = [a, b, [b[0], b[1] + depth], [a[0], a[1] + depth]];
        // the lit faces flat paper; only the shaded ones engraved
        let mut l = look;
        l.tone = [(look.tone[0] + shade).min(0.9); 2];
        if shade == 0.0 {
            l.kind = Kind::Wash;
        }
        st.flat(&q, a, 0.0, l);
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        if windows && len > 3.0 * depth * 0.4 {
            let at = |u: f32, v: f32| {
                [
                    a[0] + (b[0] - a[0]) * u,
                    a[1] + (b[1] - a[1]) * u + depth * v,
                ]
            };
            let win = [at(0.44, 0.25), at(0.56, 0.25), at(0.56, 0.5), at(0.44, 0.5)];
            let dark = Look::new(Kind::Black, 1.0, [0.0; 3], 0.0, 98.0 + i as f32).alpha(0.8);
            st.flat(&win, a, 0.0, dark);
        }
    }
}

fn area2(p: &[[f32; 2]]) -> f32 {
    let n = p.len();
    (0..n)
        .map(|i| p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1])
        .sum()
}

/// A Greek cross of reach 1 in the plan, its arms `arm` wide.
fn cross(arm: f32) -> [[f32; 2]; 12] {
    let a = arm * 0.5;
    [
        [-a, -1.0],
        [a, -1.0],
        [a, -a],
        [1.0, -a],
        [1.0, a],
        [a, a],
        [a, 1.0],
        [-a, 1.0],
        [-a, a],
        [-1.0, a],
        [-1.0, -a],
        [-a, -a],
    ]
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
pub fn weather(st: &mut Stand, at: &Layout, wx: &Weather, frame: i64, night: f32) {
    clouds(st, at, wx, frame, night);
    falling(st, at, wx);
    gusts(st, at, wx);
}

/// The plate's banks and the clouds that come, the higher ones first: nearer clouds lie lower in the sky
/// and over the farther.
fn clouds(st: &mut Stand, at: &Layout, wx: &Weather, frame: i64, night: f32) {
    let p = at.ppp;
    let mut order: Vec<(f32, usize, bool)> = (0..BANKS.len())
        .map(|i| (bank_y(at, i), i, true))
        .chain(
            wx.clouds
                .iter()
                .enumerate()
                .map(|(i, c)| (c.y * p, i, false)),
        )
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i, is_bank) in order {
        if is_bank {
            bank(st, at, i);
        } else {
            cloud(st, at, &wx.clouds[i], frame, night);
        }
    }
}

/// A cloud: a flat cut of paper, engraved in level lines by day, dark indigo by night.
fn cloud(st: &mut Stand, at: &Layout, c: &Cloud, frame: i64, night: f32) {
    let (p, f) = (at.ppp, frame as f32);
    let g = c.grown();
    if g <= 0.0 {
        return;
    }
    let open = c.open();
    let ctr = [c.x * p, c.y * p];
    let r = c.r * p * (0.3 + 0.7 * g) * (1.0 + 0.08 * open);
    let fade = 1.0 - ((c.age - c.pours - 3.0) / 3.0).clamp(0.0, 1.0);
    let day = match c.store {
        Store::Rain => [0.74, 0.78, 0.88],
        Store::Hail => [0.86, 0.88, 0.96],
        Store::Wind => [0.92, 0.86, 0.74],
    };
    // by night a cloud is dark indigo paper, its cut margin catching what light there is
    let indigo = [0.2, 0.22, 0.4];
    let wash: [f32; 3] = std::array::from_fn(|i| day[i] + (indigo[i] - day[i]) * night);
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
    // opening, it swells a little and its lines thicken underneath with what it lets go
    let kind = if night > 0.5 { Kind::Wash } else { Kind::Cloud };
    let look = Look::new(kind, 0.22, wash, 0.5 + 0.4 * night, c.seed)
        .down(ctr[1] - r, ctr[1] + 0.4 * r, 0.42 + 0.25 * open, wash)
        .alpha(fade);
    st.piece(&outline, ctr, 0.0, look);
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
            1.0 - (s.lying / MELT).clamp(0.0, 1.0)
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
