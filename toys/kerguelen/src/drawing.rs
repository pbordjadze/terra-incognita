//! The drawings and the machine that shows them. A few times a second a new drawing is made of the sea as it
//! is (`sheet.wgsl`: the washes and the ink of a frame of the 70 mm strip; `island.wgsl`: the main island,
//! drawn from a finer map so its fjords are there; the current's arrows and a tap's ring inked over it by
//! hand), and put beside the last one; every frame the Animographe's turning
//! polariser shows the two dissolving one into the other (`camera.wgsl`).

use crate::sea::{Sea, H_KM, SX, SY, W_KM};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::{Painter, Shape};
use toy_kit::Gpu;

/// The current's inked arrows, only on the jets: how many, their fewest and most segments, each segment's
/// length (km), and the slowest jet (km a day, eddies left out) that gets one.
const FLOATERS: usize = 16;
const SHORT: usize = 9;
const TAIL: usize = 22;
const SEG_KM: f32 = 8.0;
const JET: f32 = 17.0;
/// Where on the map the islands are (km), which the view keeps in sight.
const ISLANDS_Y: f32 = 330.0;
/// How much of the map (km, down) a tall screen shows.
const VIEW_KM: f32 = 1200.0;
/// The main island's finer map (tools/toys/kerguelen/build.py, `island.bin`): its box on the map (km:
/// x0, y0, x1, y1), its cells' size (km) and count.
pub const ISLAND: [f32; 4] = [536.0, 232.0, 744.0, 420.0];
const ISLAND_CELL: f32 = 0.5;
const IX: usize = 416;
const IY: usize = 376;
/// Ink, as the pen lays it.
const INK: [f32; 3] = [0.07, 0.06, 0.07];

/// Where the map lies on the screen: pixels a km, and the km at the screen's centre.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub scale: f32,
    pub center: [f32; 2],
    pub size: [f32; 2],
}

impl View {
    pub fn new(w: u32, h: u32) -> View {
        let (w, h) = (w.max(1) as f32, h.max(1) as f32);
        // the islands and the plume's first 1300 km down a phone; the map's whole width at most
        let scale = (h / VIEW_KM).max(w / W_KM);
        let vis = h / scale;
        let top = (ISLANDS_Y - 0.3 * vis).clamp(0.0, (H_KM - vis).max(0.0));
        // across, the plume's side a little nearer the middle, as far as the map allows
        let half = w / scale * 0.5;
        let cx = (W_KM * 0.5 + 70.0).clamp(half.min(W_KM * 0.5), (W_KM - half).max(W_KM * 0.5));
        View {
            scale,
            center: [cx, top + vis * 0.5],
            size: [w, h],
        }
    }
    /// A pixel's place on the map (km).
    pub fn km(&self, px: [f32; 2]) -> [f32; 2] {
        [
            self.center[0] + (px[0] - self.size[0] * 0.5) / self.scale,
            self.center[1] + (px[1] - self.size[1] * 0.5) / self.scale,
        ]
    }
    pub fn px(&self, km: [f32; 2]) -> [f32; 2] {
        [
            (km[0] - self.center[0]) * self.scale + self.size[0] * 0.5,
            (km[1] - self.center[1]) * self.scale + self.size[1] * 0.5,
        ]
    }
    fn visible(&self, km: [f32; 2], margin: f32) -> bool {
        let p = self.px(km);
        p[0] > -margin
            && p[1] > -margin
            && p[0] < self.size[0] + margin
            && p[1] < self.size[1] + margin
    }
}

struct Floater {
    p: [f32; 2],
    age: f32,
    life: f32,
}

/// A tap's ring, inked round where the iron went in, or a held finger's drop (smaller).
struct Mark {
    p: [f32; 2],
    age: f32,
    drop: bool,
}

/// The island's coast rings (km), after its land shares in `island.bin` (tools/toys/kerguelen/build.py).
fn coast_rings(data: &[u8]) -> Vec<Vec<[f32; 2]>> {
    let word = |o: usize| -> Option<[u8; 4]> { data.get(o..o + 4)?.try_into().ok() };
    let mut o = IX * IY;
    let mut out = Vec::new();
    let Some(n) = word(o) else { return out };
    o += 4;
    for _ in 0..u32::from_le_bytes(n) {
        let Some(k) = word(o) else { break };
        o += 4;
        let mut ring = Vec::new();
        for _ in 0..u32::from_le_bytes(k) {
            let (Some(x), Some(y)) = (word(o), word(o + 4)) else {
                return out;
            };
            ring.push([f32::from_le_bytes(x), f32::from_le_bytes(y)]);
            o += 8;
        }
        out.push(ring);
    }
    out
}

fn texture(gpu: &Gpu, label: &str, w: u32, h: u32, usage: wgpu::TextureUsages) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: w.max(1),
            height: h.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.format,
        usage,
        view_formats: &[],
    })
}

/// A drawing as `snap` took it: its number, its map, and its ink (over, then added).
type Snap = (i64, Vec<[f32; 4]>, Vec<Shape>, Vec<Shape>);

pub struct Drawing {
    field: Field,
    island: Field,
    camera: Backdrop,
    painter: Painter,
    sheet: wgpu::Texture,
    sheet_view: wgpu::TextureView,
    pair: wgpu::Texture,
    pub view: View,
    size: [u32; 2],
    texels: Vec<[f32; 4]>,
    /// the last two drawings `snap` took (number, map, ink), for `make` to lay on the GPU
    snaps: [Snap; 2],
    /// how many of the map's rows are ready for the next drawing
    row: usize,
    /// which drawing those rows are for: a drawing skipped (no frame drawn in its time) starts the map over,
    /// so a stale map is never shown
    row_for: i64,
    floaters: Vec<Floater>,
    marks: Vec<Mark>,
    coast: Vec<Vec<[f32; 2]>>,
    /// whether the island's map is on the GPU (sent with the first drawing, not while the toy opens)
    island_sent: bool,
    rng: u32,
    /// which half of the pair holds the newer drawing
    newer: u32,
}

fn pair_and_camera(gpu: &Gpu, w: u32, h: u32) -> (wgpu::Texture, wgpu::Texture, Backdrop) {
    let sheet = texture(
        gpu,
        "kerguelen-sheet",
        w,
        h,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let pair = texture(
        gpu,
        "kerguelen-pair",
        2 * w.max(1),
        h,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    );
    let camera = Backdrop::textured(
        gpu,
        "kerguelen-camera",
        include_str!("camera.wgsl"),
        &pair.create_view(&Default::default()),
    );
    (sheet, pair, camera)
}

impl Drawing {
    pub fn new(gpu: &Gpu, w: u32, h: u32) -> Drawing {
        let field = Field::new(
            gpu,
            "kerguelen-sheet",
            [SX as u32, SY as u32],
            include_str!("sheet.wgsl"),
            None,
        );
        let island = Field::new(
            gpu,
            "kerguelen-island",
            [IX as u32, IY as u32],
            include_str!("island.wgsl"),
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        );
        let land = include_bytes!("../data/island.bin");
        let (sheet, pair, camera) = pair_and_camera(gpu, w, h);
        let sheet_view = sheet.create_view(&Default::default());
        Drawing {
            field,
            island,
            camera,
            painter: Painter::new(gpu),
            sheet,
            sheet_view,
            pair,
            view: View::new(w, h),
            size: [w.max(1), h.max(1)],
            texels: vec![[0.0; 4]; SX * SY],
            snaps: [
                (i64::MIN, vec![[0.0; 4]; SX * SY], Vec::new(), Vec::new()),
                (i64::MIN, vec![[0.0; 4]; SX * SY], Vec::new(), Vec::new()),
            ],
            row: 0,
            row_for: i64::MIN,
            floaters: Vec::with_capacity(FLOATERS),
            marks: Vec::new(),
            coast: coast_rings(land),
            island_sent: false,
            rng: 0x1968_0429,
            newer: 0,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.field.ready() & self.island.ready() & self.camera.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, w: u32, h: u32) {
        let (sheet, pair, camera) = pair_and_camera(gpu, w, h);
        self.sheet_view = sheet.create_view(&Default::default());
        self.sheet = sheet;
        self.pair = pair;
        self.camera = camera;
        self.view = View::new(w, h);
        self.size = [w.max(1), h.max(1)];
        self.floaters.clear();
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    /// Readies drawing `d`'s map a share at a time: by `part` (0..1) of the way to it, that much.
    pub fn prepare(&mut self, sea: &Sea, d: i64, part: f32) {
        if d != self.row_for {
            self.row_for = d;
            self.row = 0;
        }
        let to = ((part.clamp(0.0, 1.0) * SY as f32) as usize).min(SY);
        if to > self.row {
            sea.texels(&mut self.texels, self.row..to);
            self.row = to;
        }
    }

    pub fn mark(&mut self, p: [f32; 2]) {
        if self.marks.len() > 12 {
            self.marks.remove(0);
        }
        self.marks.push(Mark {
            p,
            age: 0.0,
            drop: false,
        });
    }

    /// A held finger's drop of iron.
    pub fn drop(&mut self, p: [f32; 2]) {
        if self.marks.len() > 12 {
            self.marks.remove(0);
        }
        self.marks.push(Mark {
            p,
            age: 0.0,
            drop: true,
        });
    }

    /// The current's lines drift with the water (`dt` days; `secs` toy seconds), and new ones are
    /// begun where old ones ran off, ran aground or ended.
    pub fn drift(&mut self, sea: &Sea, dt: f32, secs: f32) {
        for m in &mut self.marks {
            m.age += secs;
        }
        self.marks.retain(|m| m.age < 1.2);
        let view = self.view;
        let mut k = 0;
        while k < self.floaters.len() {
            let f = &mut self.floaters[k];
            let v = sea.flow(f.p);
            f.p[0] += v[0] * dt;
            f.p[1] += v[1] * dt;
            f.age += dt;
            let gone = f.age > f.life
                || !view.visible(f.p, 40.0)
                || sea.land(f.p)
                || !f.p.iter().all(|x| x.is_finite());
            if gone {
                self.floaters.swap_remove(k);
            } else {
                k += 1;
            }
        }
        let mut tries = 0;
        while self.floaters.len() < FLOATERS && tries < 24 {
            tries += 1;
            let px = [self.rand() * view.size[0], self.rand() * view.size[1]];
            let p = view.km(px);
            // only on the jets, and more where they run fastest
            if sea.land(p) || sea.jet(p) < JET + 14.0 * self.rand() {
                continue;
            }
            let life = 6.0 + 8.0 * self.rand();
            self.floaters.push(Floater { p, age: 0.0, life });
        }
    }

    /// The pen's lines for this drawing: from each floater an arrow along the current, longer where it runs
    /// faster, curling where the eddies turn it, its head where the water is going; the compass; the taps'
    /// rings.
    fn ink(&mut self, sea: &Sea, d: i64, k: f32) {
        let view = self.view;
        let seed = d as f32 * 0.37;
        for (i, f) in self.floaters.iter().enumerate() {
            let fade = (f.age / 2.0).min(1.0) * ((f.life - f.age) / 2.0).clamp(0.0, 1.0);
            let jet = sea.jet(f.p);
            // long, and longer where the jet runs faster: a few long lines down the jets, not rain
            let n = (SHORT + ((jet - JET) / 1.5).max(0.0) as usize).min(TAIL);
            if fade <= 0.0 || jet < JET * 0.8 {
                continue;
            }
            let jitter = |q: f32| ((q + seed + i as f32 * 1.7).sin() * 43758.545).fract() - 0.5;
            let mut p = f.p;
            let mut a = view.px(p);
            let mut dir = [0.0, 1.0];
            for s in 0..n {
                let v = sea.flow(p);
                let m = v[0].hypot(v[1]).max(1e-3);
                p = [p[0] + v[0] / m * SEG_KM, p[1] + v[1] / m * SEG_KM];
                let b = view.px(p);
                let b = [
                    b[0] + jitter(s as f32) * 0.6 * k,
                    b[1] + jitter(s as f32 + 9.0) * 0.6 * k,
                ];
                // thin at the tail, the pen pressing as it goes
                let along = (s + 1) as f32 / n as f32;
                self.painter.line(
                    a,
                    b,
                    (0.3 + 0.45 * along) * k,
                    0.7,
                    [INK[0], INK[1], INK[2], 0.62 * fade * (0.35 + 0.65 * along)],
                );
                let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-3);
                dir = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                a = b;
            }
            // the head: two barbs back from the point
            let barb = 6.5 * k;
            for side in [-1.0f32, 1.0] {
                let (c, s) = (0.866f32, 0.5 * side);
                let back = [-(dir[0] * c - dir[1] * s), -(dir[0] * s + dir[1] * c)];
                let e = [a[0] + back[0] * barb, a[1] + back[1] * barb];
                self.painter
                    .line(a, e, 0.8 * k, 0.7, [INK[0], INK[1], INK[2], 0.75 * fade]);
            }
        }
        self.coastline(d, k);
        self.compass(k);
        for m in &self.marks {
            let c = view.px(m.p);
            let t = m.age / 1.2;
            if m.drop {
                // a drop: a rust bead, and a small ring spreading from it
                let r = (3.0 + 14.0 * t.sqrt()) * k;
                self.painter
                    .ring(c, r, 0.9 * k, 0.8, [0.62, 0.16, 0.05, 0.85 * (1.0 - t)]);
                self.painter
                    .disc(c, 3.2 * k, 0.8, [0.62, 0.16, 0.05, 0.9 * (1.0 - t * t)]);
                continue;
            }
            let r = (10.0 + 34.0 * t.sqrt()) * k;
            self.painter
                .ring(c, r, 1.1 * k, 0.8, [0.45, 0.17, 0.06, 0.9 * (1.0 - t)]);
            self.painter.disc(
                c,
                (5.0 * (1.0 - t)).max(0.0) * k,
                0.8,
                [0.50, 0.20, 0.07, 1.0 - t],
            );
        }
    }

    /// The coast of the main island, one closed ink line round it and each of its islands, the pen's
    /// hand wandering a little, new each drawing.
    fn coastline(&mut self, d: i64, k: f32) {
        let view = self.view;
        let seed = (d % 9973) as f32 * 0.731;
        let wob = |p: [f32; 2]| {
            let q = p[0] * 0.21 + p[1] * 0.17 + seed;
            [
                (q.sin() + (q * 2.3).cos()) * 0.25,
                ((q * 1.3).cos() + (q * 1.7).sin()) * 0.25,
            ]
        };
        for ring in &self.coast {
            if !ring.iter().any(|p| view.visible(*p, 20.0)) {
                continue;
            }
            let mut a = view.px(ring[ring.len() - 1]);
            for (i, p) in ring.iter().enumerate() {
                let w = wob(*p);
                let b = view.px([p[0] + w[0], p[1] + w[1]]);
                let weight = 1.0 + 0.25 * ((i as f32 * 0.13 + seed).sin());
                self.painter
                    .line(a, b, 0.55 * weight * k, 0.7, [INK[0], INK[1], INK[2], 1.0]);
                a = b;
            }
        }
    }

    /// The compass rose, inked in a corner as a chart has it: four points, the north's long and filled
    /// (to the right: the map is turned so the current runs down the phone), the others open.
    fn compass(&mut self, k: f32) {
        let c = [34.0 * k, self.view.size[1] - 70.0 * k];
        let col = [INK[0], INK[1], INK[2], 0.9];
        // north, east (down), south, west: each a point's direction on the screen and its length
        let points = [
            ([1.0f32, 0.0f32], 22.0f32),
            ([0.0, 1.0], 13.0),
            ([-1.0, 0.0], 13.0),
            ([0.0, -1.0], 13.0),
        ];
        for (i, (d, l)) in points.iter().enumerate() {
            let tip = [c[0] + d[0] * l * k, c[1] + d[1] * l * k];
            let side = [-d[1], d[0]];
            let half = 4.0 * k;
            let l1 = [c[0] + side[0] * half, c[1] + side[1] * half];
            let l2 = [c[0] - side[0] * half, c[1] - side[1] * half];
            self.painter.line(l1, tip, 0.6 * k, 0.6, col);
            self.painter.line(l2, tip, 0.6 * k, 0.6, col);
            if i == 0 {
                // the north point filled, stroke by stroke
                for s in 0..7 {
                    let t = s as f32 / 6.0;
                    let b = [l1[0] + (l2[0] - l1[0]) * t, l1[1] + (l2[1] - l1[1]) * t];
                    self.painter.line(b, tip, 0.9 * k, 0.6, col);
                }
            }
        }
        self.painter.ring(c, 7.5 * k, 0.5 * k, 0.6, col);
    }

    /// Takes drawing `d` of the sea as it is now: the map's rows not yet readied for it (all of them for a
    /// drawing nobody readied) and its ink. Done in the update, as its time comes, so what each drawing shows
    /// is the same however many frames are drawn; `make` puts it on the GPU.
    pub fn snap(&mut self, sea: &Sea, d: i64, ppp: f32) {
        if d != self.row_for {
            self.row_for = d;
            self.row = 0;
        }
        sea.texels(&mut self.texels, self.row..SY);
        self.row = SY;
        let over = std::mem::take(&mut self.painter.shapes_over);
        let add = std::mem::take(&mut self.painter.shapes_add);
        self.ink(sea, d, ppp);
        // into the older of the two
        let k = usize::from(self.snaps[0].0 > self.snaps[1].0);
        let slot = &mut self.snaps[k];
        slot.0 = d;
        slot.1.copy_from_slice(&self.texels);
        slot.2 = std::mem::replace(&mut self.painter.shapes_over, over);
        slot.3 = std::mem::replace(&mut self.painter.shapes_add, add);
    }

    /// Whether `snap` holds drawing `d`.
    pub fn has(&self, d: i64) -> bool {
        self.snaps.iter().any(|s| s.0 == d)
    }

    /// Makes drawing `d`, as `snap` took it, and lays it beside the last.
    pub fn make(&mut self, gpu: &Gpu, d: i64, ppp: f32) {
        if !self.island_sent {
            let land = include_bytes!("../data/island.bin");
            let cells: Vec<[f32; 4]> = (0..IX * IY)
                .map(|k| {
                    [
                        land.get(k).map_or(0.0, |&b| b as f32 / 255.0),
                        0.0,
                        0.0,
                        0.0,
                    ]
                })
                .collect();
            self.island.upload(gpu, &cells);
            self.island_sent = true;
        }
        let Some(k) = self.snaps.iter().position(|s| s.0 == d) else {
            return;
        };
        self.field.upload(gpu, &self.snaps[k].1);
        let v = self.view;
        let params = BackdropParams {
            time: 0.0,
            scale: v.scale,
            center: v.center,
            p: [
                (d % 9973) as f32,
                ppp,
                ISLAND_CELL,
                0.0,
                ISLAND[0],
                ISLAND[1],
                ISLAND[2],
                ISLAND[3],
            ],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.field
            .render(gpu, &mut enc, &self.sheet_view, self.size, &params, true);
        self.island
            .render(gpu, &mut enc, &self.sheet_view, self.size, &params, false);
        self.painter.shapes_over.clear();
        self.painter.shapes_add.clear();
        self.painter.shapes_over.extend_from_slice(&self.snaps[k].2);
        self.painter.shapes_add.extend_from_slice(&self.snaps[k].3);
        self.painter
            .render(gpu, &mut enc, &self.sheet_view, self.size, None);
        self.newer ^= 1;
        enc.copy_texture_to_texture(
            self.sheet.as_image_copy(),
            wgpu::TexelCopyTextureInfo {
                texture: &self.pair,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: self.newer * self.size[0],
                    y: 0,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: self.size[0],
                height: self.size[1],
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit([enc.finish()]);
    }

    /// The frame: the two drawings through the polariser at `turn` (0..1 of its quarter turn).
    pub fn show(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        turn: f32,
        frame: f32,
        ppp: f32,
        motion: bool,
    ) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.newer as f32,
                turn.clamp(0.0, 1.0),
                frame,
                ppp,
                if motion { 1.0 } else { 0.0 },
                0.0,
                0.0,
                0.0,
            ],
        };
        self.camera
            .render(gpu, &mut enc, target, self.size, &params);
        gpu.queue.submit([enc.finish()]);
    }
}
