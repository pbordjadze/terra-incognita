//! The photograph: the boulder field in full sun, cast ray by ray on the CPU a band of rows at a time
//! (`Toy::warm`, then `update` after a resize), as the Kinetograph's colour-blind film saw it. The emulsion
//! of 1894 took only blue and violet light: blue sky prints white and the green woods nearly black, a rust
//! rind darker than the stone under it, and the shadows, lit by the blue sky, brighter than the eye sees
//! them. Each pixel keeps the film's exposure and which rock it shows (`develop.wgsl` reads both, to make a
//! struck rock shiver as it rings).

use crate::field::{dot, hash, norm, unit, Field, Rock, EYE, WOODS};
use crate::skin;

/// The sun: well up on the left and a little behind the camera (toward the sun), so it rakes across the
/// stones' faces and every block throws its shadow to the right.
pub const SUN: [f32; 3] = [-0.74, 0.58, -0.2];

/// The grid that finds the rocks near a point (cells of `CELL` m).
const CELL: f32 = 2.0;
const GX: i32 = 80;
const GZ: i32 = 27;
const X0: f32 = -80.0;

pub struct Photo {
    pub size: [u32; 2],
    /// RGBA8: exposure, rock id + 1 (low, high byte), 255
    pub px: Vec<u8>,
    /// the next row to cast
    row: u32,
    depth: Vec<f32>,
    id: Vec<u32>,
    grid: Vec<Vec<u16>>,
    /// each rock's box on the screen (for this size)
    boxes: Vec<Option<[f32; 4]>>,
}

/// A slice's work, in ray tests (`find`'s, and `SHADE` a pixel shaded): a few milliseconds on a phone.
pub const WORK: usize = 22_000;
const SHADE: usize = 45;

impl Photo {
    pub fn new(field: &Field, size: [u32; 2]) -> Photo {
        let mut grid = vec![Vec::new(); (GX * 2 * GZ) as usize];
        for (i, r) in field.rocks.iter().enumerate() {
            let big = r.r[0].max(r.r[2]);
            let (a0, a1) = (cell_x(r.c[0] - big), cell_x(r.c[0] + big));
            let (b0, b1) = (cell_z(r.c[2] - big), cell_z(r.c[2] + big));
            for gz in b0..=b1 {
                for gx in a0..=a1 {
                    grid[(gz * GX * 2 + gx) as usize].push(i as u16);
                }
            }
        }
        let n = (size[0] * size[1]) as usize;
        Photo {
            size,
            px: vec![0; n * 4],
            row: 0,
            depth: vec![f32::MAX; n],
            id: vec![0; n],
            grid,
            boxes: Vec::new(),
        }
    }

    /// Rows cast so far.
    pub fn rows(&self) -> u32 {
        self.row
    }

    /// Whether every row is cast.
    pub fn done(&self) -> bool {
        self.row >= self.size[1]
    }

    /// Starts again at a new size (the same field).
    pub fn restart(&mut self, size: [u32; 2]) {
        let n = (size[0] * size[1]) as usize;
        self.size = size;
        self.row = 0;
        self.px.clear();
        self.px.resize(n * 4, 0);
        self.depth.clear();
        self.depth.resize(n, f32::MAX);
        self.id.clear();
        self.id.resize(n, 0);
        self.boxes.clear();
    }

    /// Casts the next rows, as many as a slice's work allows (counted in ray tests, so a slice costs the
    /// same few milliseconds wherever the rows fall: the woods are cheap, the near boulders dear).
    pub fn slice(&mut self, field: &Field) {
        self.slice_of(field, WORK);
    }

    /// A slice of `budget` ray tests (a frame's share, after a resize, is smaller than a warming slice).
    pub fn slice_of(&mut self, field: &Field, budget: usize) {
        let [w, h] = self.size;
        let aspect = w as f32 / h as f32;
        if self.boxes.len() != field.rocks.len() {
            self.boxes = field.rocks.iter().map(|r| bounds(r, aspect)).collect();
        }
        let mut work = 0usize;
        while !self.done() && work < budget {
            let y = self.row;
            work += self.find(field, y) + w as usize * SHADE;
            self.shade(field, y, aspect);
            self.row += 1;
        }
    }

    /// Shades one row from what `find` saw.
    fn shade(&mut self, field: &Field, y: u32, aspect: f32) {
        let [w, h] = self.size;
        let eye = [0.0, EYE, 0.0];
        // metres a pixel covers, a metre ahead
        let pix = 2.0 * crate::field::tan_half(aspect) / h as f32;
        for x in 0..w {
            let i = (y * w + x) as usize;
            let d = Field::ray(
                (x as f32 + 0.5) / w as f32,
                (y as f32 + 0.5) / h as f32,
                aspect,
            );
            let id = self.id[i] & 0xFFFF;
            let v = if id > 0 {
                let r = &field.rocks[id as usize - 1];
                let t = self.depth[i];
                let p = [eye[0] + d[0] * t, eye[1] + d[1] * t, eye[2] + d[2] * t];
                self.stone(field, r, id - 1, p, t * pix, d)
            } else {
                beyond(eye, d)
            };
            let e = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            self.px[i * 4] = e;
            self.px[i * 4 + 1] = (id & 255) as u8;
            self.px[i * 4 + 2] = (id >> 8) as u8;
            self.px[i * 4 + 3] = 255;
        }
    }

    /// Which rock each pixel of row `y` sees first: every rock whose box on the screen covers the row,
    /// its pixels' rays tested against it. Gives the ray tests made.
    fn find(&mut self, field: &Field, y: u32) -> usize {
        let [w, h] = self.size;
        let aspect = w as f32 / h as f32;
        let eye = [0.0, EYE, 0.0];
        let v = (y as f32 + 0.5) / h as f32;
        let mut tests = 0;
        for (k, r) in field.rocks.iter().enumerate() {
            let Some(b) = self.boxes[k] else { continue };
            if v < b[1] || v > b[3] {
                continue;
            }
            let x0 = (b[0] * w as f32).floor().max(0.0) as u32;
            let x1 = ((b[2] * w as f32).ceil().min(w as f32)).max(0.0) as u32;
            tests += (x1 - x0.min(x1)) as usize;
            for x in x0..x1 {
                let i = (y * w + x) as usize;
                let d = Field::ray((x as f32 + 0.5) / w as f32, v, aspect);
                if let Some((t, on)) = Field::hit(r, eye, d) {
                    if t < self.depth[i] {
                        self.depth[i] = t;
                        self.id[i] = (k as u32 + 1) | (on << 16);
                    }
                }
            }
        }
        tests
    }

    /// The exposure of a point on a boulder: one hard sun on its skin's relief (`skin.rs`), the blue
    /// sky's fill in what of the sky it sees, `fp` metres a pixel there, `view` the ray's way.
    fn stone(&self, field: &Field, r: &Rock, me: u32, p: [f32; 3], fp: f32, view: [f32; 3]) -> f32 {
        let m = Field::grain(r, p);
        let n0 = Field::rounded(r, p);
        let l = norm(SUN);
        let sk = skin::Skin::new(r, m, n0, fp, p[1]);
        let lit = sk.light(r, m, l);
        let n = lit.n;
        let sun =
            if dot(n, l) > 0.0 && dot(n0, l) > 0.0 && lit.sun > 0.0 && !self.shaded(field, me, p) {
                rough(n, l, [-view[0], -view[1], -view[2]]) * lit.sun
            } else {
                0.0
            };
        // the skylight is mostly blue, so the film sees it, but the sun is the one hard light; the lowest
        // sides, the gaps and the hollows get little of either
        let up = 0.5 + 0.5 * n[1];
        let low = ((p[1] + 0.25) / 1.4).clamp(0.1, 1.0);
        let near = self.crowd(field, me, p);
        let sky = 0.4 * up * low * near * lit.ao;
        lit.albedo * (1.55 * sun + sky) * 3.1
    }

    /// Whether another boulder stands between a point and the sun.
    fn shaded(&self, field: &Field, me: u32, p: [f32; 3]) -> bool {
        let l = norm(SUN);
        let mut step = 0.0;
        let mut last = -1;
        while step < 9.0 {
            let q = [p[0] + l[0] * step, p[1] + l[1] * step, p[2] + l[2] * step];
            if q[1] > 4.2 {
                return false;
            }
            let c = cell_index(q[0], q[2]);
            if c != last {
                last = c;
                if c >= 0 {
                    for &k in &self.grid[c as usize] {
                        if k as u32 == me {
                            continue;
                        }
                        if Field::hit(&field.rocks[k as usize], p, l).is_some() {
                            return true;
                        }
                    }
                }
            }
            step += 0.9;
        }
        false
    }

    /// How open a point is to the sky: hemmed in by the boulders round it, darker.
    fn crowd(&self, field: &Field, me: u32, p: [f32; 3]) -> f32 {
        let c = cell_index(p[0], p[2]);
        if c < 0 {
            return 1.0;
        }
        let mut k = 1.0_f32;
        for &j in &self.grid[c as usize] {
            if j as u32 == me {
                continue;
            }
            let r = &field.rocks[j as usize];
            let top = r.c[1] + r.r[1];
            let dx = r.c[0] - p[0];
            let dz = r.c[2] - p[2];
            let far = (dx * dx + dz * dz).sqrt() - r.r[0].max(r.r[2]);
            if top > p[1] && far < 1.2 {
                k *= 0.78 + 0.22 * (far.max(0.0) / 1.2);
            }
        }
        k.max(0.35)
    }
}

/// A rough stone's diffuse light (Oren and Nayar, 1994, its slopes' spread σ = 0.4 rad): flatter than
/// Lambert's to the terminator and brighter toward the sun's own side, as stone is and plaster is not.
fn rough(n: [f32; 3], l: [f32; 3], v: [f32; 3]) -> f32 {
    let ci = dot(n, l).max(0.0);
    let cr = dot(n, v).clamp(1e-3, 1.0);
    let (a, b) = (0.837, 0.288);
    let lp = [l[0] - n[0] * ci, l[1] - n[1] * ci, l[2] - n[2] * ci];
    let vp = [v[0] - n[0] * cr, v[1] - n[1] * cr, v[2] - n[2] * cr];
    let ll = dot(lp, lp).sqrt();
    let lv = dot(vp, vp).sqrt();
    let cphi = if ll > 1e-4 && lv > 1e-4 {
        (dot(lp, vp) / (ll * lv)).max(0.0)
    } else {
        0.0
    };
    let (si, sr) = (
        (1.0 - ci * ci).max(0.0).sqrt(),
        (1.0 - cr * cr).max(0.0).sqrt(),
    );
    // sin of the larger angle, tan of the smaller
    let (sa, tb) = if ci < cr {
        (si, sr / cr)
    } else {
        (sr, si / ci.max(1e-3))
    };
    ci * (a + b * cphi * sa * tb)
}

/// What a ray that meets no boulder sees: the gaps between them, the woods at the field's head, the sky.
fn beyond(eye: [f32; 3], d: [f32; 3]) -> f32 {
    // the ground, down between the boulders: dark, a few leaves
    if d[1] < 0.0 {
        let t = -eye[1] / d[1];
        let z = eye[2] + d[2] * t;
        if z < WOODS + 3.0 {
            let x = eye[0] + d[0] * t;
            return 0.025 + 0.05 * value2([x * 3.0, z * 3.0], 7);
        }
    }
    // the woods, a wall of oak and tulip trees past the field's head
    let t = (WOODS + 4.0 - eye[2]) / d[2].max(1e-4);
    let x = eye[0] + d[0] * t;
    let y = eye[1] + d[1] * t;
    let crown = 9.5 + 5.0 * value2([x * 0.08, 0.5], 3) + 2.5 * value2([x * 0.4, 1.5], 4);
    if y < crown {
        // leaves: green prints nearly black; trunks' grey bark catches some sky
        let leaf = value2([x * 1.3, y * 1.3], 5) * 0.5 + value2([x * 4.0, y * 4.0], 6) * 0.5;
        let s = x * 0.37 + 0.4 * value2([y * 0.1, x * 0.05], 8);
        let lane = s - s.floor();
        let wide = 0.04 + 0.08 * value2([s.floor() * 3.7, 0.0], 9);
        let trunk =
            (lane < wide && y < crown - 3.0 - 3.0 * value2([s.floor(), 1.0], 2)) as i32 as f32;
        let sunlit = (leaf > 0.7) as i32 as f32;
        let low = (y / crown).clamp(0.0, 1.0);
        return 0.04 + 0.07 * sunlit * low + 0.16 * trunk * (0.6 + 0.4 * leaf);
    }
    // the sky: blue, so white on the film; the sun's side a little brighter
    let glow = (dot(d, norm(SUN)) * 0.5 + 0.5).powf(3.0);
    0.86 + 0.12 * glow
}

/// A rock's box on the screen (u0, v0, u1, v1), if any of it is in front of the eye.
fn bounds(r: &Rock, aspect: f32) -> Option<[f32; 4]> {
    let big = r.r[0].max(r.r[2]);
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut any = false;
    for i in 0..8 {
        let p = [
            r.c[0] + if i & 1 == 0 { -big } else { big },
            r.c[1] + if i & 2 == 0 { -r.r[1] } else { r.r[1] },
            r.c[2] + if i & 4 == 0 { -big } else { big },
        ];
        match Field::project(p, aspect) {
            Some((uv, _)) => {
                any = true;
                b[0] = b[0].min(uv[0]);
                b[1] = b[1].min(uv[1]);
                b[2] = b[2].max(uv[0]);
                b[3] = b[3].max(uv[1]);
            }
            // a corner behind the eye: the box runs off the bottom of the screen
            None => {
                b[3] = 1.0;
            }
        }
    }
    if !any || b[2] < 0.0 || b[0] > 1.0 || b[1] > 1.0 || b[3] < 0.0 {
        return None;
    }
    Some([b[0].max(0.0), b[1].max(0.0), b[2].min(1.0), b[3].min(1.0)])
}

fn cell_x(x: f32) -> i32 {
    (((x - X0) / CELL).floor() as i32).clamp(0, GX * 2 - 1)
}

fn cell_z(z: f32) -> i32 {
    ((z / CELL).floor() as i32).clamp(0, GZ - 1)
}

fn cell_index(x: f32, z: f32) -> i32 {
    let gx = ((x - X0) / CELL).floor() as i32;
    let gz = (z / CELL).floor() as i32;
    if !(0..GX * 2).contains(&gx) || !(0..GZ).contains(&gz) {
        return -1;
    }
    gz * GX * 2 + gx
}

/// Value noise in 2-D and 3-D (smooth, 0..1).
pub fn value2(p: [f32; 2], seed: u32) -> f32 {
    let (ix, iy) = (p[0].floor(), p[1].floor());
    let (fx, fy) = (p[0] - ix, p[1] - iy);
    let (wx, wy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let h = |dx: i32, dy: i32| {
        unit(hash(
            (ix as i32 + dx) as u32 ^ hash((iy as i32 + dy) as u32 ^ seed),
        ))
    };
    let a = h(0, 0) + (h(1, 0) - h(0, 0)) * wx;
    let b = h(0, 1) + (h(1, 1) - h(0, 1)) * wx;
    a + (b - a) * wy
}
