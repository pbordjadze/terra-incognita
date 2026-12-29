//! The colourist's wash: Julius's Cartoon Filmads offered colour from its first years by colouring "each
//! frame of each print of the film by hand" (Lambiek). A black-and-white positive, then transparent dye
//! brushed onto each frame of it: so the colour never quite keeps to the shapes, it overruns their edges by
//! a brush's width and shifts a little from frame to frame (no two frames were painted alike), it pools
//! darker where the brush stopped, and on the black of the board it can't be seen at all. Laid over the
//! print with a multiply (`dye.wgsl`), as dye over the silver.

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct DyeVert {
    pub pos: [f32; 2],
    /// The brush's own coordinates (px), for its streaks.
    pub q: [f32; 2],
    /// The dye's colour, and how near the wash's edge (0 middle, 1 edge).
    pub col: [f32; 4],
    /// The stroke's seed, how strong, the brush's direction.
    pub s: [f32; 4],
}

pub const MAX_DYE: usize = 30_000;

/// The colours on the colourist's bench (straight RGB, as each multiplies the print's white).
pub const LEAF: [f32; 3] = [0.42, 0.72, 0.30];
pub const LEAF_OLD: [f32; 3] = [0.30, 0.55, 0.26];
pub const ANT: [f32; 3] = [1.0, 0.52, 0.16];
pub const LEGS: [f32; 3] = [0.78, 0.42, 0.2];
pub const TWIG: [f32; 3] = [0.62, 0.44, 0.30];
pub const BLUSH: [f32; 3] = [0.98, 0.86, 0.62];

pub struct Dye {
    pub verts: Vec<DyeVert>,
    pub idx: Vec<u32>,
    /// The frame being coloured (each frame's brush differs) and its registration error, px.
    pub frame: f32,
    pub reg: [f32; 2],
    pub ppp: f32,
    tri: Vec<usize>,
}

fn h(a: f32, b: f32) -> f32 {
    crate::stand::hash(a, b)
}

impl Dye {
    pub fn new(ppp: f32) -> Dye {
        Dye {
            verts: Vec::with_capacity(8192),
            idx: Vec::with_capacity(24_000),
            frame: 0.0,
            reg: [0.0, 0.0],
            ppp,
            tri: Vec::with_capacity(128),
        }
    }

    pub fn clear(&mut self, frame: f32, steady: bool) {
        self.verts.clear();
        self.idx.clear();
        self.frame = frame;
        let k = if steady { 0.0 } else { 1.0 };
        self.reg = [
            (h(frame, 11.0) - 0.5) * 2.6 * self.ppp * k,
            (h(frame, 12.0) - 0.5) * 2.0 * self.ppp * k,
        ];
    }

    /// A wash over the shape `outline`, overrunning it by `over` px: its middle, and a rim where the dye
    /// pooled as it dried.
    pub fn wash(
        &mut self,
        outline: &[[f32; 2]],
        col: [f32; 3],
        strength: f32,
        over: f32,
        seed: f32,
    ) {
        let n = outline.len();
        if n < 3 || self.verts.len() + 2 * n.min(96) > MAX_DYE {
            return;
        }
        let step = n.div_ceil(96);
        let pts: Vec<[f32; 2]> = outline.iter().step_by(step).copied().collect();
        let m = pts.len();
        let ccw = signed_area(&pts) > 0.0;
        let f = self.frame;
        let dir = h(seed, f) * std::f32::consts::PI;
        let s = [seed, strength, dir, 0.0];
        let reg = self.reg;
        let rim = (2.5 * self.ppp).max(over * 0.6);
        let base = self.verts.len() as u32;
        let mut inner = Vec::with_capacity(m);
        for i in 0..m {
            let (a, b) = (pts[(i + m - 1) % m], pts[(i + 1) % m]);
            let (tx, ty) = (b[0] - a[0], b[1] - a[1]);
            let l = tx.hypot(ty).max(1e-3);
            // the outward normal, whichever way the outline runs
            let (mut nx, mut ny) = (ty / l, -tx / l);
            if !ccw {
                (nx, ny) = (-nx, -ny);
            }
            let o = over * (0.55 + 0.9 * h(seed + i as f32 * 0.37, f * 0.13));
            let p = [pts[i][0] + nx * o, pts[i][1] + ny * o];
            let q = [p[0] - nx * rim, p[1] - ny * rim];
            for (v, e) in [(p, 1.0), (q, 0.0)] {
                self.verts.push(DyeVert {
                    pos: [v[0] + reg[0], v[1] + reg[1]],
                    q: v,
                    col: [col[0], col[1], col[2], e],
                    s,
                });
            }
            inner.push(q);
        }
        for i in 0..m as u32 {
            let j = (i + 1) % m as u32;
            let (p0, q0, p1, q1) = (
                base + 2 * i,
                base + 2 * i + 1,
                base + 2 * j,
                base + 2 * j + 1,
            );
            self.idx.extend([p0, p1, q1, p0, q1, q0]);
        }
        // the middle, clipped into triangles over the rim's inner corners (every second vertex)
        let start = self.idx.len();
        crate::stand::ear_clip(&inner, 0, &mut self.idx, &mut self.tri);
        for k in &mut self.idx[start..] {
            *k = base + 2 * *k + 1;
        }
    }
}

impl Dye {
    /// Every wash since `from` slid by `d`, with the sheet under it.
    pub fn slide(&mut self, from: usize, d: [f32; 2]) {
        for v in self.verts.iter_mut().skip(from) {
            v.pos[0] += d[0];
            v.pos[1] += d[1];
            v.q[0] += d[0];
            v.q[1] += d[1];
        }
    }
}

/// The players' own colours, by ant number: aniline dyes a colourist kept on the bench, none of them the
/// leaves' green or the ants' own orange, each strong enough to find from across a room.
pub const PLAYERS: [[f32; 3]; 12] = [
    [0.22, 0.42, 1.0],  // ultramarine
    [1.0, 0.2, 0.62],   // magenta
    [1.0, 0.9, 0.12],   // chrome yellow
    [0.58, 0.3, 0.95],  // violet
    [0.15, 0.85, 0.95], // cyan
    [0.95, 0.12, 0.14], // scarlet
    [1.0, 0.62, 0.8],   // rose
    [0.1, 0.55, 0.62],  // teal
    [0.75, 0.9, 1.0],   // ice blue
    [0.55, 0.22, 0.4],  // claret
    [0.98, 0.98, 0.98], // left white
    [0.45, 0.32, 0.2],  // sepia
];

/// The colour of ant number `n` (1-based).
pub fn player(n: u8) -> [f32; 3] {
    PLAYERS[(usize::from(n.max(1)) - 1) % PLAYERS.len()]
}

fn signed_area(p: &[[f32; 2]]) -> f32 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f32>()
        * 0.5
}
