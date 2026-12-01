//! The cut-outs on the table: each figure is pieces of black card (`data/figures.png`, cut by
//! tools/toys/sardines/build.py) joined at hinges, as Reiniger's were ("every limb being cut separately and joined
//! with wire hinges"). Posing a figure is laying each piece down where its hinge on the piece before it puts it,
//! turned by that joint's angle; the card is drawn by `table.rs`. A figure facing the other way is the same
//! figure turned over, as a card turned over on the glass.

use std::collections::HashMap;

/// One piece laid on the table, as the GPU takes it: where its hinge is (px), its frame (px a metre along its
/// own x and y), how much light it stops (0 to 1: black card at 1; see `under_tissue` and `lit` for the rest),
/// and which piece.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
pub struct Laid {
    pub at: [f32; 2],
    pub ax: [f32; 2],
    pub ay: [f32; 2],
    pub stop: f32,
    pub piece: f32,
}

#[derive(serde::Deserialize)]
struct PieceJson {
    px: [f32; 4],
    #[serde(rename = "box")]
    bx: [f32; 4],
    joints: HashMap<String, [f32; 2]>,
}

#[derive(serde::Deserialize)]
struct SheetJson {
    size: f32,
    pieces: HashMap<String, PieceJson>,
}

/// The pieces by number: their place on the sheet (uv) and their box about the hinge (m), for the shader.
pub struct Pieces {
    pub uv: Vec<[f32; 4]>,
    pub bx: Vec<[f32; 4]>,
    ids: HashMap<String, usize>,
    joints: Vec<HashMap<String, [f32; 2]>>,
}

impl Pieces {
    pub fn load(json: &[u8]) -> anyhow::Result<Pieces> {
        let s: SheetJson = serde_json::from_slice(json)?;
        let mut names: Vec<&String> = s.pieces.keys().collect();
        names.sort();
        let mut p = Pieces {
            uv: Vec::new(),
            bx: Vec::new(),
            ids: HashMap::new(),
            joints: Vec::new(),
        };
        for (i, n) in names.into_iter().enumerate() {
            let q = &s.pieces[n];
            p.uv.push([
                q.px[0] / s.size,
                q.px[1] / s.size,
                (q.px[0] + q.px[2]) / s.size,
                (q.px[1] + q.px[3]) / s.size,
            ]);
            p.bx.push(q.bx);
            p.ids.insert(n.clone(), i);
            p.joints.push(q.joints.clone());
        }
        anyhow::ensure!(p.uv.len() <= 16, "more pieces than the shader holds");
        Ok(p)
    }

    pub fn id(&self, name: &str) -> usize {
        self.ids.get(name).copied().unwrap_or(0)
    }

    /// Where `joint` sits on piece `id` (m), or the hinge itself.
    pub fn joint(&self, id: usize, joint: &str) -> [f32; 2] {
        self.joints[id].get(joint).copied().unwrap_or([0.0, 0.0])
    }
}

/// A piece's frame in screen pixels: its hinge and its two axes (px a metre).
#[derive(Clone, Copy)]
pub struct Frame {
    pub at: [f32; 2],
    pub ax: [f32; 2],
    pub ay: [f32; 2],
}

impl Frame {
    /// A point of this piece (m about its hinge) on the screen.
    pub fn point(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.at[0] + self.ax[0] * p[0] + self.ay[0] * p[1],
            self.at[1] + self.ax[1] * p[0] + self.ay[1] * p[1],
        ]
    }

    /// The frame of a piece hinged at `j` on this one, turned by `angle` (rad, toward this piece's y).
    pub fn hinge(&self, j: [f32; 2], angle: f32) -> Frame {
        let (s, c) = angle.sin_cos();
        Frame {
            at: self.point(j),
            ax: [
                self.ax[0] * c + self.ay[0] * s,
                self.ax[1] * c + self.ay[1] * s,
            ],
            ay: [
                -self.ax[0] * s + self.ay[0] * c,
                -self.ax[1] * s + self.ay[1] * c,
            ],
        }
    }
}

/// The table's view: where the world (m; x right, y up, the surface at 0) lands on the screen (px).
#[derive(Clone, Copy)]
pub struct View {
    /// the screen's centre x and the surface's y (px), and px a metre
    pub origin: [f32; 2],
    pub scale: f32,
}

impl View {
    pub fn px(&self, p: [f32; 2]) -> [f32; 2] {
        [
            self.origin[0] + p[0] * self.scale,
            self.origin[1] - p[1] * self.scale,
        ]
    }

    pub fn world(&self, px: [f32; 2]) -> [f32; 2] {
        [
            (px[0] - self.origin[0]) / self.scale,
            (self.origin[1] - px[1]) / self.scale,
        ]
    }

    /// A figure's frame: at `p` (m), heading `d` (a unit vector), `size` times its cut size, turned over when
    /// it faces left so its back stays up.
    pub fn figure(&self, p: [f32; 2], d: [f32; 2], size: f32, left: bool) -> Frame {
        let s = self.scale * size;
        // heading on the screen (y down)
        let hx = [d[0] * s, -d[1] * s];
        // its up: the heading turned a quarter toward the world's up (on the screen, y down), or the other way
        let up = [hx[1], -hx[0]];
        let ay = if left { [-up[0], -up[1]] } else { up };
        Frame {
            at: self.px(p),
            ax: hx,
            ay,
        }
    }
}

/// A piece on a lower glass under a sheet of tissue, as Reiniger laid figures farther off: the tissue spreads
/// the light round it, so where such pieces overlap they are no darker than one (`k`, 0 to 1, how much light
/// one stops). table.wgsl reads a stop above 1 this way.
pub fn under_tissue(k: f32) -> f32 {
    1.0 + k
}

/// A hole cut where a lamp shines up through it: brighter, `k` times more light (a bubble). table.wgsl reads a
/// stop below 0 this way.
pub fn lit(k: f32) -> f32 {
    -k
}

/// The laid pieces of one exposure, with the names looked up once.
pub struct Laying<'a> {
    pub pieces: &'a Pieces,
    pub out: Vec<Laid>,
}

impl Laying<'_> {
    pub fn lay(&mut self, f: Frame, piece: usize, stop: f32) {
        self.out.push(Laid {
            at: f.at,
            ax: f.ax,
            ay: f.ay,
            stop,
            piece: piece as f32,
        });
    }
}
