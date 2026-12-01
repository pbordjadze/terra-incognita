//! The stencils laid on each frame of film before it is sprayed (`batik.wgsl` sprays them): Harry Smith
//! laid gummed paper dots ("come clean" dots, and the rings sold to reinforce binder holes) and tape on the
//! clear 35 mm strip, sprayed a colour, greased the strip with Vaseline, lifted the dots and sprayed again,
//! so each colour sits inlaid in its own stencilled shape (`SOURCES.md`). Here each toe is a dot cut to its
//! shape (a round-ended strip), its colour the dye its heat calls for; the sea and the sand are tape.
//!
//! What is laid is written into a texture, a texel a pixel: red the dye (an index into the palette, /15),
//! green the stencil's own number (where two stencils meet the film shows a seam). Laid again for every
//! frame, each by hand, so every stencil sits a little differently each time (`wobble`). Cold lava is laid
//! once into `base`, the ground, and copied under each frame. Steam is laid apart, as grease (`steam`).

use crate::coast::Coast;
use crate::flow::{seg_dist, temperature, Flow, Toe, CLOCK, CRUST};
use crate::lobe;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// The dyes, by index (the palette is `batik.rs`'s).
pub const GROUND: u8 = 0;
pub const GROUND2: u8 = 1;
pub const CRUST_A: u8 = 2;
pub const CRUST_B: u8 = 3;
pub const SILVER: u8 = 4;
pub const MAROON: u8 = 5;
pub const CRIMSON: u8 = 6;
pub const RED: u8 = 7;
pub const ORANGE: u8 = 8;
pub const YELLOW: u8 = 9;
pub const WHITE: u8 = 10;
pub const SEA: u8 = 11;
pub const SEA_DEEP: u8 = 12;
pub const SURF: u8 = 13;
pub const SAND: u8 = 14;
pub const WET: u8 = 15;

/// A stencil texel is two numbers, its dye and its stencil (`code`), so two bytes; steam's grease is one.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg8Unorm;
const STEAM_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// Steam is laid at a quarter of the frame's pixels: grease has no edges to keep.
pub const STEAM_DIV: u32 = 4;

/// The dye a surface at `temp` °C calls for: the colours of incandescence, white-yellow above about
/// 1050 °C through orange and cherry red to a dull red below 800, then the glassy grey skin and black.
pub fn dye(temp: f32, id: u32) -> u8 {
    match temp {
        t if t > 1075.0 => WHITE,
        t if t > 1010.0 => YELLOW,
        t if t > 950.0 => ORANGE,
        t if t > 880.0 => RED,
        t if t > 800.0 => CRIMSON,
        t if t > 715.0 => MAROON,
        t if t > 650.0 => SILVER,
        _ => crust(id),
    }
}

fn crust(id: u32) -> u8 {
    if hash(id, 7) < 0.5 {
        CRUST_A
    } else {
        CRUST_B
    }
}

pub fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

fn code(dye: u8, id: u32) -> [f32; 4] {
    [dye as f32 / 15.0, hash(id, 1) * 0.96 + 0.02, 0.0, 1.0]
}

fn target(
    gpu: &Gpu,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

/// The stencil's textures, a screen's size: cut anew when the screen changes size, nothing else with them.
struct Sheets {
    base: wgpu::Texture,
    base_view: wgpu::TextureView,
    tex: wgpu::Texture,
    view: wgpu::TextureView,
    steam: wgpu::Texture,
    steam_view: wgpu::TextureView,
}

impl Sheets {
    fn new(gpu: &Gpu, size: [u32; 2]) -> Sheets {
        use wgpu::TextureUsages as U;
        let base = target(
            gpu,
            "pahoehoe-base",
            size,
            FORMAT,
            U::RENDER_ATTACHMENT | U::COPY_SRC,
        );
        let tex = target(
            gpu,
            "pahoehoe-stencil",
            size,
            FORMAT,
            U::RENDER_ATTACHMENT | U::COPY_DST | U::TEXTURE_BINDING,
        );
        let ss = [size[0].div_ceil(STEAM_DIV), size[1].div_ceil(STEAM_DIV)];
        let steam = target(
            gpu,
            "pahoehoe-steam",
            ss,
            STEAM_FORMAT,
            U::RENDER_ATTACHMENT | U::TEXTURE_BINDING,
        );
        Sheets {
            base_view: base.create_view(&Default::default()),
            base,
            view: tex.create_view(&Default::default()),
            tex,
            steam_view: steam.create_view(&Default::default()),
            steam,
        }
    }

    fn destroy(&self) {
        self.base.destroy();
        self.tex.destroy();
        self.steam.destroy();
    }
}

pub struct Stencil {
    pub size: [u32; 2],
    sheets: Sheets,
    painter: Painter,
    /// steam's own painter: a painter's size is written once a submit, and steam's is smaller
    vapour: Painter,
    /// pixels a point
    k: f32,
    /// the frame being laid (its hand's wobble)
    frame: u32,
}

impl Stencil {
    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32, seed: u32) -> Stencil {
        let mut s = Stencil {
            size,
            sheets: Sheets::new(gpu, size),
            painter: Painter::with_format(gpu, FORMAT),
            vapour: Painter::with_format(gpu, STEAM_FORMAT),
            k: ppp.max(0.1),
            frame: 0,
        };
        s.ground(gpu, seed);
        s
    }

    /// The stencil cut anew for a screen of `size` pixels, on fresh ground; the painters are kept. The old
    /// textures are given back (and the GPU waited on, so they are gone) before the new ones are made, so
    /// the two sizes are never held at once and the new ones can take the old ones' memory.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32, seed: u32) {
        self.sheets.destroy();
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        self.size = size;
        self.k = ppp.max(0.1);
        self.sheets = Sheets::new(gpu, size);
        self.ground(gpu, seed);
    }

    /// The frame's stencil, as laid (red the dye, green the stencil).
    pub fn view(&self) -> &wgpu::TextureView {
        &self.sheets.view
    }

    /// The frame's steam, as greased.
    pub fn steam_view(&self) -> &wgpu::TextureView {
        &self.sheets.steam_view
    }

    /// The older flows the new lava comes down over: the ground, lobes of old pāhoehoe in two shades.
    fn ground(&mut self, gpu: &Gpu, seed: u32) {
        let (w, h) = (self.size[0] as f32 / self.k, self.size[1] as f32 / self.k);
        let k = self.k;
        let n = ((w * h) / 900.0) as u32;
        for i in 0..n.min(900) {
            let (x, y) = (hash(seed, i * 5) * w, hash(seed, i * 5 + 1) * h);
            let a = hash(seed, i * 5 + 2) * std::f32::consts::TAU;
            let r = 7.0 + 16.0 * hash(seed, i * 5 + 3);
            let l = r * (0.5 + 2.0 * hash(seed, i * 5 + 4));
            let d = if i % 3 == 0 { GROUND2 } else { GROUND };
            let b = [x + a.cos() * l, y + a.sin() * l];
            self.painter.line(
                [x * k, y * k],
                [b[0] * k, b[1] * k],
                r * k,
                0.6,
                code(d, 0x6000 + i),
            );
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let clear = code(GROUND, 0x5FFF);
        self.painter.render(
            gpu,
            &mut enc,
            &self.sheets.base_view,
            self.size,
            Some([clear[0] as f64, clear[1] as f64, 0.0, 1.0]),
        );
        gpu.queue.submit([enc.finish()]);
    }

    /// Lays cold toes into the ground for good.
    pub fn bake(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        toes: &mut Vec<Toe>,
        t: f32,
        on_crust: bool,
    ) {
        if toes.is_empty() {
            return;
        }
        let k = self.k;
        for toe in toes.drain(..) {
            let temp = temperature(toe.ages(t, on_crust)[0] * CLOCK);
            let d = dye(temp, toe.id).min(SILVER);
            let d = if d == SILVER { crust(toe.id) } else { d };
            let (dots, n) = lobe::dots(&toe);
            for (c, r) in dots.iter().take(n) {
                self.painter
                    .disc([c[0] * k, c[1] * k], r * k, 0.6, code(d, toe.id));
            }
            // the ropes stay in the cold crust, a glassy sheen in the wrinkles
            let (arcs, m) = lobe::ropes(&toe);
            for (j, arc) in arcs.iter().take(m).enumerate() {
                for s in 0..4 {
                    self.painter.line(
                        [arc[s][0] * k, arc[s][1] * k],
                        [arc[s + 1][0] * k, arc[s + 1][1] * k],
                        0.45 * k,
                        0.6,
                        code(
                            SILVER,
                            0x7100_0000 | toe.id.wrapping_mul(4).wrapping_add(j as u32),
                        ),
                    );
                }
            }
        }
        self.painter
            .render(gpu, enc, &self.sheets.base_view, self.size, None);
    }

    /// A stencil's place on this frame: the hand never lays it twice the same (`amp` points).
    fn wobble(&self, id: u32, amp: f32) -> [f32; 2] {
        [
            (hash(id, self.frame * 2) - 0.5) * 2.0 * amp,
            (hash(id, self.frame * 2 + 1) - 0.5) * 2.0 * amp,
        ]
    }

    fn strip(&mut self, a: [f32; 2], b: [f32; 2], r: f32, dye: u8, id: u32, amp: f32) {
        let o = self.wobble(id, amp);
        let rr = r * (1.0 + (hash(id, self.frame + 77) - 0.5) * 0.08);
        let k = self.k;
        self.painter.line(
            [(a[0] + o[0]) * k, (a[1] + o[1]) * k],
            [(b[0] + o[0]) * k, (b[1] + o[1]) * k],
            rr.max(0.3) * k,
            0.6,
            code(dye, id),
        );
    }

    /// Lays this frame's stencils (`frame`: the film's frame number) and its steam.
    pub fn lay(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        flow: &Flow,
        frame: u32,
        amp: f32,
    ) {
        self.frame = frame;
        enc.copy_texture_to_texture(
            self.sheets.base.as_image_copy(),
            self.sheets.tex.as_image_copy(),
            wgpu::Extent3d {
                width: self.size[0].max(1),
                height: self.size[1].max(1),
                depth_or_array_layers: 1,
            },
        );
        self.coast(&flow.coast, amp);
        self.toes(flow, amp);
        self.marks(flow, amp);
        self.painter
            .render(gpu, enc, &self.sheets.view, self.size, None);
        self.steam(gpu, enc, &flow.coast);
    }

    fn coast(&mut self, c: &Coast, amp: f32) {
        let bw = c.bin_w();
        let h = c.h;
        // the black sand, then the sea over it, a strip of tape a bin
        for i in 0..c.bins() {
            let x = i as f32 * bw;
            let top = c.shore[i] - c.sand[i];
            self.strip(
                [x, top],
                [x, c.shore[i] + 6.0],
                bw * 0.62,
                SAND,
                0x1000 + i as u32,
                amp * 0.5,
            );
        }
        for i in 0..c.bins() {
            let x = i as f32 * bw;
            let r = bw * 0.7;
            self.strip(
                [x, c.shore[i] + r],
                [x, h + 60.0],
                r,
                SEA,
                0x1100,
                amp * 0.3,
            );
        }
        for i in 0..c.bins() {
            let x = i as f32 * bw;
            let r = bw * 0.8;
            let y = c.shore0[i].max(c.shore[i]) + h * 0.075 + (i as f32 * 0.7).sin() * 4.0;
            self.strip([x, y + r], [x, h + 60.0], r, SEA_DEEP, 0x1200, amp * 0.3);
        }
        // the swell's line coming in, and the foam where it breaks
        let (out, strength) = c.swell_line();
        if strength > 0.15 && out > 5.0 {
            for i in 0..c.bins() - 1 {
                let (x0, x1) = (i as f32 * bw, (i + 1) as f32 * bw);
                let (y0, y1) = (c.smooth_shore(i) + out, c.smooth_shore(i + 1) + out);
                self.strip(
                    [x0, y0],
                    [x1, y1],
                    0.6 + 1.0 * strength,
                    SURF,
                    0x1300 + i as u32,
                    amp * 0.4,
                );
            }
        }
        if out < 14.0 {
            for i in (0..c.bins()).step_by(2) {
                let x = i as f32 * bw + bw * 0.5;
                let y = c.shore[i] + 3.0 + out * 0.5;
                self.strip(
                    [x - bw * 0.6, y],
                    [x + bw * 0.6, y],
                    1.6,
                    SURF,
                    0x1400 + i as u32,
                    amp,
                );
            }
        }
        for (j, (p, age)) in c.rings.iter().enumerate() {
            let o = self.wobble(0x1500 + j as u32, amp);
            let k = self.k;
            let r = (6.0 + age * 30.0) * k;
            self.painter.ring(
                [(p[0] + o[0]) * k, (p[1] + o[1]) * k],
                r,
                1.6 * k,
                0.6,
                code(SURF, 0x1500 + j as u32),
            );
        }
    }

    /// A dot of the stencil laid by hand: placed by its own `wob` (each gummed dot sits a little
    /// differently each frame), coded as `id` (dots of one toe share a code, so no seam runs between them).
    fn dot(&mut self, c: [f32; 2], r: f32, dye: u8, id: u32, wob: u32, amp: f32) {
        let o = self.wobble(wob, amp);
        let rr = r * (1.0 + (hash(wob, self.frame + 77) - 0.5) * 0.1);
        let k = self.k;
        self.painter.line(
            [(c[0] + o[0]) * k, (c[1] + o[1]) * k],
            [(c[0] + o[0]) * k, (c[1] + o[1]) * k],
            rr.max(0.3) * k,
            0.6,
            code(dye, id),
        );
    }

    fn toes(&mut self, flow: &Flow, amp: f32) {
        // three passes, so the toes run together as one flow: every glowing toe's skin first, then the
        // bodies over them (a skin shows only at the flow's edge, never between two toes), then the hot
        // lava breaking through
        for pass in 0..3 {
            for toe in flow.toes.iter() {
                self.toe(flow, toe, pass, amp);
            }
        }
    }

    fn toe(&mut self, flow: &Flow, toe: &Toe, pass: u32, amp: f32) {
        let temps = toe
            .ages(flow.t, flow.on[CRUST])
            .map(|a| temperature(a * CLOCK));
        let body = dye(temps[0], toe.id);
        let mid = dye(temps[1], toe.id);
        let bud = dye(temps[2], toe.id);
        let id = toe.id.wrapping_mul(4);
        // one spraying of a dye covers every toe that wears it, as Smith inlaid a colour through one
        // stencil: two toes of a heat run together with no seam, and a seam shows where the heat changes
        let sheet = 0x0B0D_0000;
        let (dots, n) = lobe::dots(toe);
        let wob = toe.id.wrapping_mul(32);
        match pass {
            // the skin: round a glowing toe a rim of the next cooler dye, one outline (its dots share a code)
            0 if body >= CRIMSON => {
                for (i, (c, r)) in dots.iter().take(n).enumerate() {
                    self.dot(*c, r + 1.3, body - 1, sheet, wob + i as u32, amp);
                }
            }
            1 => {
                for (i, (c, r)) in dots.iter().take(n).enumerate() {
                    self.dot(*c, *r, body, sheet, wob + i as u32, amp);
                }
                // the skin's ropes, once it has chilled enough to wrinkle
                if (SILVER..=CRIMSON).contains(&body) {
                    self.ropes(toe, body.saturating_sub(1).max(SILVER), amp);
                }
            }
            2 => {
                let dl = seg_dist(toe.tip, toe.root, toe.root).max(1e-3);
                let dir = [
                    (toe.tip[0] - toe.root[0]) / dl,
                    (toe.tip[1] - toe.root[1]) / dl,
                ];
                let r = toe.r;
                // the front half, where the skin is still stretching, a shade hotter: one swelling, not a
                // ring inside a ring
                if mid != body && dl > r * 0.8 {
                    let a = [
                        toe.root[0] + dir[0] * dl * 0.6,
                        toe.root[1] + dir[1] * dl * 0.6,
                    ];
                    self.strip(a, toe.tip, r * 0.78, mid, id + 2, amp);
                }
                // the bud: fresh lava breaking through the skin at the very front, past the old edge
                if bud != body {
                    let c = [
                        toe.tip[0] + dir[0] * r * 0.45,
                        toe.tip[1] + dir[1] * r * 0.45,
                    ];
                    self.dot(c, r * 0.68, bud, id + 3, wob + 16, amp);
                }
            }
            _ => {}
        }
    }

    fn ropes(&mut self, toe: &Toe, d: u8, amp: f32) {
        let (arcs, n) = lobe::ropes(toe);
        for (j, arc) in arcs.iter().take(n).enumerate() {
            let id = 0x7000_0000 | toe.id.wrapping_mul(4).wrapping_add(j as u32);
            for s in 0..4 {
                self.strip(arc[s], arc[s + 1], 0.7, d, id, amp * 0.8);
            }
        }
    }

    fn marks(&mut self, flow: &Flow, amp: f32) {
        let t = flow.t;
        for (j, c) in flow.cracks.iter().enumerate() {
            let age = t - c.born;
            let id = 0x2000 + j as u32 * 8;
            let d = if c.dry {
                // a fresh break in old rock shows pale, then weathers into the ground
                if age < 2.0 {
                    SURF
                } else {
                    SILVER
                }
            } else {
                // the glow in a crack is the lava under the crust, hotter than the skin
                dye(temperature((age - 1.0).max(0.0) * CLOCK * 0.6), id)
            };
            let w = c.width * if c.dry { 0.8 } else { 1.0 };
            for s in 0..4 {
                self.strip(c.pts[s], c.pts[s + 1], w, d, id, amp * 0.6);
            }
        }
        // water leaves no mark of its own: on lava it flashes to steam and the toe's skin goes dark, on
        // bare rock it runs off
        for (j, g) in flow.coast.grains.iter().enumerate() {
            let d = if g.age < 0.25 { RED } else { SAND };
            self.strip(g.p, g.p, g.r, d, 0x4000 + j as u32, 0.0);
        }
    }

    fn steam(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, c: &Coast) {
        let k = self.k / STEAM_DIV as f32;
        for p in c.steam.iter() {
            let life = (p.age / p.life).clamp(0.0, 1.0);
            let a = p.a * (1.0 - life) * (p.age / 0.3).min(1.0);
            // a puff drawn out along the wind, as a plume is
            let tail = [
                p.p[0] - crate::coast::WIND[0] * 0.6,
                p.p[1] - crate::coast::WIND[1] * 0.6,
            ];
            self.vapour.glow(
                [p.p[0] * k, p.p[1] * k],
                [tail[0] * k, tail[1] * k],
                p.r * k * 0.4,
                p.r * k,
                [1.0, 1.0, 1.0, a],
            );
        }
        let ss = [
            self.size[0].div_ceil(STEAM_DIV),
            self.size[1].div_ceil(STEAM_DIV),
        ];
        self.vapour
            .render(gpu, enc, &self.sheets.steam_view, ss, Some([0.0; 4]));
    }
}
