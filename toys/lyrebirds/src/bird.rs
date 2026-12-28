//! A male superb lyrebird, cut from paper: a grey-brown body, a rufous throat, long dark legs, and the tail
//! of sixteen feathers (two broad lyrates notched with pale windows, twelve fine filamentaries cut from
//! tissue, two narrow medians). Singing from a perch he holds the tail folded behind him; dancing on his
//! mound he throws it forward over his back and head, a silvery canopy (Dalziell et al. 2022, Fig. 2).

use crate::paper::{Sheet, Table};

/// A place in a seat's frame onto the screen: the frame's origin and its two axes, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Xf {
    pub o: [f32; 2],
    pub ax: [f32; 2],
    pub ay: [f32; 2],
}

impl Xf {
    pub fn px(&self, q: [f32; 2]) -> [f32; 2] {
        [
            self.o[0] + self.ax[0] * q[0] + self.ay[0] * q[1],
            self.o[1] + self.ax[1] * q[0] + self.ay[1] * q[1],
        ]
    }
}

/// How the bird stands now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// Where his feet are, in the seat's frame (points; y toward the middle).
    pub at: [f32; 2],
    pub scale: f32,
    /// +1 facing his player's right, -1 their left.
    pub face: f32,
    /// The tail: 0 folded behind, 1 thrown over his head.
    pub fan: f32,
    /// The beak open (0..1) and the throat swelling with it.
    pub beak: f32,
    /// Head raised (his turn) 1, at rest 0, hung (he lost) -1.
    pub head: f32,
    /// A dance step's sway, -1..1.
    pub sway: f32,
    /// The tail's shiver (the filamentaries quivering as he sings), 0..1.
    pub shiver: f32,
    /// The tail hanging limp, closed and down (he lost), 0..1.
    pub droop: f32,
    /// His leg bands' colour (his player's).
    pub band: [f32; 4],
    pub seed: f32,
}

const BODY: [f32; 4] = [0.33, 0.27, 0.22, 1.0];
const THROAT: [f32; 4] = [0.66, 0.36, 0.20, 1.0];
const LEG: [f32; 4] = [0.17, 0.15, 0.14, 1.0];
const LYRATE: [f32; 4] = [0.30, 0.22, 0.16, 1.0];
const WINDOW: [f32; 4] = [0.86, 0.76, 0.60, 1.0];
const FILAMENT: [f32; 4] = [0.92, 0.91, 0.86, 0.95];
const MEDIAN: [f32; 4] = [0.36, 0.31, 0.27, 1.0];

/// A quadratic curve's point at `s`.
fn bez(a: [f32; 2], c: [f32; 2], b: [f32; 2], s: f32) -> [f32; 2] {
    let r = 1.0 - s;
    [
        r * r * a[0] + 2.0 * r * s * c[0] + s * s * b[0],
        r * r * a[1] + 2.0 * r * s * c[1] + s * s * b[1],
    ]
}

fn mix2(a: [f32; 2], b: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

/// The bird's own frame: x forward, y up, points from his feet, onto the screen.
struct Body<'a> {
    xf: &'a Xf,
    p: &'a Pose,
}

impl Body<'_> {
    fn px(&self, q: [f32; 2]) -> [f32; 2] {
        let s = self.p.scale;
        let lean = 0.05 * self.p.sway;
        let (x, y) = (q[0] + lean * q[1], q[1]);
        self.xf
            .px([self.p.at[0] + self.p.face * x * s, self.p.at[1] + y * s])
    }
}

/// Lays the bird on the table: tail first if it is behind him, over him if it is thrown forward.
pub fn draw(t: &mut Table, xf: &Xf, p: &Pose, outline: &mut Vec<[f32; 2]>) {
    let b = Body { xf, p };
    if p.fan < 0.5 {
        tail(t, &b, outline);
    }
    legs(t, &b);
    trunk(t, &b, outline);
    head(t, &b, outline);
    if p.fan >= 0.5 {
        tail(t, &b, outline);
    }
}

fn legs(t: &mut Table, b: &Body) {
    let s = b.p.scale;
    let sw = 3.0 * b.p.sway;
    for (foot, knee, hip) in [
        ([-6.0 + sw, 0.0], [-3.0, 13.0], [-2.0, 26.0]),
        ([7.0 + sw, 0.0], [5.0, 13.0], [4.0, 26.0]),
    ] {
        let path = [b.px(foot), b.px(knee), b.px(hip)];
        t.strip(
            &path,
            2.6 * s,
            3.6 * s,
            Sheet::Paper,
            LEG,
            b.p.seed + foot[0],
            0.6,
        );
        // his colour bands, two rings of coloured plastic on the shank
        let shank = [b.px(mix2(foot, knee, 0.35)), b.px(mix2(foot, knee, 0.75))];
        t.strip(
            &shank,
            5.6 * s,
            5.6 * s,
            Sheet::Paper,
            b.p.band,
            b.p.seed + 8.0 + foot[0],
            0.5,
        );
        let toes = [b.px([foot[0] - 5.0, 0.0]), b.px([foot[0] + 7.0, 0.0])];
        t.strip(
            &toes,
            1.8 * s,
            1.8 * s,
            Sheet::Paper,
            LEG,
            b.p.seed + 3.0,
            0.4,
        );
    }
}

fn trunk(t: &mut Table, b: &Body, o: &mut Vec<[f32; 2]>) {
    // the body: a long egg, the rump lower than the breast
    o.clear();
    let hang = -4.0 * b.p.head.min(0.0);
    for i in 0..22 {
        let a = std::f32::consts::TAU * i as f32 / 22.0;
        let (c, sn) = (a.cos(), a.sin());
        let fat = if c > 0.0 { 1.0 } else { 0.86 };
        let x = 31.0 * c;
        let y = 40.0 - hang + 18.0 * sn * fat - 6.0 * (-c).max(0.0) + 2.0 * c;
        o.push(b.px([x, y]));
    }
    let pts = std::mem::take(o);
    t.piece(&pts, Sheet::Paper, BODY, b.p.seed, 1.3, 0.5);
    *o = pts;
}

fn head(t: &mut Table, b: &Body, o: &mut Vec<[f32; 2]>) {
    let p = b.p;
    let s = p.scale;
    let up = p.head;
    let hx = 30.0 + 3.0 * p.beak - 4.0 * (-up).max(0.0);
    let hy = 72.0 + 8.0 * up.max(0.0) - 16.0 * (-up).max(0.0);
    // the neck, then the throat swelling as he sings
    let neck = [
        b.px([16.0, 46.0]),
        b.px([24.0, 58.0]),
        b.px([hx - 2.0, hy - 3.0]),
    ];
    t.strip(
        &neck,
        15.0 * s,
        10.0 * s,
        Sheet::Paper,
        BODY,
        p.seed + 1.0,
        0.8,
    );
    o.clear();
    let tr = 5.5 + 3.0 * p.beak;
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.0;
        o.push(b.px([hx - 5.0 + tr * a.cos(), hy - 12.0 + 8.0 * a.sin()]));
    }
    let pts = std::mem::take(o);
    t.piece(&pts, Sheet::Paper, THROAT, p.seed + 2.0, 0.4, 0.4);
    o.clear();
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.0;
        o.push(b.px([hx + 9.0 * a.cos(), hy + 7.5 * a.sin()]));
    }
    t.piece(o, Sheet::Paper, BODY, p.seed + 4.0, 0.9, 0.4);
    // the beak: two blades of dark paper, the lower dropped open as he sings
    let gape = 0.45 * p.beak;
    let tip = [hx + 13.0, hy + 0.5];
    let upper = [
        b.px([hx + 6.0, hy + 3.0]),
        b.px(tip),
        b.px([hx + 6.0, hy - 1.0]),
    ];
    t.piece(&upper, Sheet::Paper, LEG, p.seed + 5.0, 0.3, 0.0);
    let (sn, c) = gape.sin_cos();
    let low = [hx + 5.0 + 8.0 * c, hy - 1.0 - 8.0 * sn];
    let lower = [
        b.px([hx + 6.0, hy - 1.0]),
        b.px(low),
        b.px([hx + 6.0, hy - 3.5]),
    ];
    t.piece(&lower, Sheet::Paper, LEG, p.seed + 6.0, 0.3, 0.0);
    // the eye
    o.clear();
    for i in 0..8 {
        let a = std::f32::consts::TAU * i as f32 / 8.0;
        o.push(b.px([hx + 2.5 + 1.3 * a.cos(), hy + 2.0 + 1.3 * a.sin()]));
    }
    t.piece(
        o,
        Sheet::Paper,
        [0.08, 0.07, 0.06, 1.0],
        p.seed + 7.0,
        0.0,
        0.0,
    );
    *o = pts;
}

/// One feather: from the rump along a curve set by how far the tail is thrown forward; `j` its place in
/// the fan (-1..1).
fn feather(b: &Body, j: f32, len: f32, path: &mut [[f32; 2]; 14]) {
    let p = b.p;
    let rump = [-27.0, 36.0];
    let f = p.fan;
    let wave = p.shiver * 1.6 * (p.seed * 3.0 + j * 9.0).sin();
    // folded: back and a little down, the feathers close together; thrown: up over the back and forward
    // over the head, spread into a canopy
    let c0 = [rump[0] - 0.5 * len, rump[1] + 4.0 + 10.0 * j];
    let e0 = [rump[0] - 0.8 * len, rump[1] - 40.0 + 16.0 * j];
    // thrown: each feather arcs up from the rump and over, the fan's back edge straight up, its front
    // reaching past his head and falling in front of it
    let phi = 1.35 - 1.55 * (j + 1.0) * 0.5;
    let e1 = [rump[0] + len * phi.cos(), rump[1] + len * phi.sin()];
    let c1 = [
        rump[0] + 0.75 * len * (phi + 0.75).cos(),
        rump[1] + 0.75 * len * (phi + 0.75).sin(),
    ];
    // limp: closed up and hanging down behind him
    let c2 = [rump[0] - 0.22 * len, rump[1] - 0.2 * len + 3.0 * j];
    let e2 = [rump[0] - 0.5 * len + 4.0 * j, rump[1] - 0.48 * len];
    let d = p.droop.clamp(0.0, 1.0);
    let c = mix2(mix2(c0, c1, f), c2, d);
    let e = mix2(mix2(e0, e1, f), e2, d);
    for (i, q) in path.iter_mut().enumerate() {
        let s = i as f32 / 13.0;
        let mut pt = bez(rump, c, e, s);
        pt[1] += wave * s * s;
        *q = b.px(pt);
    }
}

fn tail(t: &mut Table, b: &Body, o: &mut Vec<[f32; 2]>) {
    let s = b.p.scale;
    let mut path = [[0.0f32; 2]; 14];
    // the filamentaries: fine tissue, twelve of them
    for k in 0..12 {
        let j = (k as f32 / 11.0) * 2.0 - 1.0;
        feather(b, 0.9 * j, 104.0 - 6.0 * j.abs(), &mut path);
        let wide = 2.6 + 2.4 * b.p.fan;
        t.strip(
            &path,
            wide * s,
            1.2 * s,
            Sheet::Tissue,
            FILAMENT,
            b.p.seed + 10.0 + k as f32,
            0.3,
        );
    }
    // the medians
    for (k, j) in [-0.08f32, 0.08].iter().enumerate() {
        feather(b, *j, 108.0, &mut path);
        t.strip(
            &path,
            2.4 * s,
            1.4 * s,
            Sheet::Paper,
            MEDIAN,
            b.p.seed + 30.0 + k as f32,
            0.3,
        );
    }
    // the lyrates, outermost, broad and dark, their pale windows cut along them
    for (k, j) in [-1.0f32, 1.0].iter().enumerate() {
        feather(b, *j, 112.0, &mut path);
        t.strip(
            &path,
            7.5 * s,
            3.5 * s,
            Sheet::Paper,
            LYRATE,
            b.p.seed + 40.0 + k as f32,
            0.8,
        );
        for w in 3..12 {
            let (a, c) = (path[w], path[w + 1]);
            let m = mix2(a, c, 0.5);
            let (dx, dy) = (c[0] - a[0], c[1] - a[1]);
            let l = dx.hypot(dy).max(1e-3);
            let r = 1.3 * s * t.ppp * (1.0 - w as f32 / 16.0);
            let (ux, uy) = (dx / l * r * 1.6, dy / l * r * 1.6);
            let (nx, ny) = (-dy / l * r, dx / l * r);
            o.clear();
            o.extend([
                [m[0] - ux, m[1] - uy],
                [m[0] + nx, m[1] + ny],
                [m[0] + ux, m[1] + uy],
                [m[0] - nx, m[1] - ny],
            ]);
            t.piece(
                o,
                Sheet::Paper,
                WINDOW,
                b.p.seed + 50.0 + w as f32,
                0.0,
                0.0,
            );
        }
    }
}
