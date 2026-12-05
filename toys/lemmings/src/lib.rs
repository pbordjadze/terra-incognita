//! Lemmings (a working title): Norway lemmings under the snow at Finse, on Hardangervidda, as a BBC Ceefax
//! page. The lemmings run and breed in the space at the ground under the snow; stoats hunt them in their
//! own runs; a snowy owl sits on a rock above and drops on what it hears (`life.rs`, `birds.rs`). The years
//! run underneath (`years.rs`): dry winters bring a lemming year every three or four, the stoats follow a
//! year behind, a winter of rain freezing on the ground ices the runs shut. A finger presses into the snow
//! (the lemmings near it bolt) or into the sky (the owl drops there); a drag runs the years.
//!
//! Drawn the long way, as teletext was: the picture wanted (`scene.rs`) is written as the bytes of 40-column
//! rows under the medium's rules (`encode.rs`: a colour change costs its cell, Hold Mosaics, a new
//! background), the rows sent one after another as the broadcast sent them, each decoded on arrival as a
//! set decoded it (`teletext.rs`), drawn by the SAA5050's ROM and rounding (`page.wgsl`) and shown on a
//! shadow-mask tube (`crt.wgsl`).

pub mod birds;
pub mod encode;
pub mod life;
pub mod page;
pub mod scene;
pub mod sound;
pub mod sprites;
pub mod teletext;
pub mod years;

use encode::{Encoder, W};
use life::{Hole, Life};
use page::Numbers;
use scene::{Canvas, Layout, Moment};
use sound::Sound;
use teletext::{Cell, Page, COLS, MAX_ROWS};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use years::{snow_depth, Years, FIRST, LAST};

/// Where it is: Finse, on the Hardangervidda by the Bergen line (lon, lat).
pub const PLACE: (f64, f64) = (7.504, 60.602);

/// The model's weather, drawn from this seed (a run whose early peaks fall every three or four years).
pub const SEED: u32 = 0x5EED_1222;
/// A cell's height over its width on a 625-line set: 20 lines over 12 half-dots of the SAA5050's 6 MHz
/// clock, whose pixels are 14.75:12 wide (Bedstead's notes).
const CELL_ASPECT: f32 = 20.0 / (12.0 * 14.75 / 12.0);
/// Rows a second the broadcast brings: 8 data lines a field (the 1976 specification's two lines gave 100,
/// four pages a second), and the slower rate with Reduce Motion.
const ROWS_HZ: f64 = 400.0;
const STILL_ROWS_HZ: f64 = 100.0;
/// Opening, the set searches for the page this long (seconds), the header rolling through the pages as
/// they go by; then the page comes in a row at a time, as it was sent in 1976 (two lines a field).
const SEARCH: f64 = 0.8;
const ARRIVING_ROWS_HZ: f64 = STILL_ROWS_HZ;
/// The simulation's step.
const STEP: f64 = 1.0 / 25.0;
/// Points of drag for one year.
const PT_PER_YEAR: f64 = 34.0;
/// Where the idle page rests in its winter (from October 1): mid-February.
const REST: f64 = 0.38;
/// The flash: three parts shown to one hidden, about 0.78 times a second.
const FLASH_PERIOD: f64 = 1.28;

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    dragging: bool,
}

/// Where the page sits on the glass (pixels).
#[derive(Clone, Copy, Debug)]
struct Glass {
    left: f32,
    top: f32,
    width: f32,
    height: f32,
}

fn glass(w: u32, h: u32) -> (usize, Glass) {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let rows = ((h / (w / 40.0 * CELL_ASPECT)).floor() as usize).clamp(24, MAX_ROWS);
    let cell_h = (h / rows as f32).min(w / 40.0 * CELL_ASPECT);
    let width = 40.0 * cell_h / CELL_ASPECT;
    let height = rows as f32 * cell_h;
    (
        rows,
        Glass {
            left: (w - width) * 0.5,
            top: (h - height) * 0.5,
            width,
            height,
        },
    )
}

/// The decoder's output, as many lines as the most rows the page holds (one texture for any layout, so a
/// resize never builds the tube's pipeline again).
fn raster_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("lemmings-raster"),
            size: wgpu::Extent3d {
                width: 480,
                height: (MAX_ROWS * 20) as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn camera(ctx: &Ctx, raster: &wgpu::TextureView) -> Backdrop {
    Backdrop::textured(&ctx.gpu, "lemmings-crt", include_str!("crt.wgsl"), raster)
}

pub struct Lemmings {
    years: Years,
    life: Life,
    /// the page's time in years: the winter's autumn year and, in the fraction, the season from October 1
    t: f64,
    page: Page,
    cells: Vec<[Cell; COLS]>,
    texels: Vec<[f32; 4]>,
    wanted: Vec<u8>,
    enc: Encoder,
    layout: Layout,
    glass: Glass,
    field: Field,
    crt: Backdrop,
    raster: wgpu::TextureView,
    /// the next row to be sent and the rows owed
    cursor: usize,
    owed: f64,
    uploaded: bool,
    drawn_flash: Option<bool>,
    sound: Sound,
    fingers: Vec<Finger>,
    now: f64,
    acc: f64,
    /// seconds since the set was asked for the page, and whether the whole page has come round once
    rolling: f64,
    arrived: bool,
    /// the word that flashes beside the chart (ICED, PEAK), if any
    flag: Option<&'static str>,
    motion: bool,
    size: [u32; 2],
    /// pixels a point, as last laid out (anchors are asked without a context)
    ppp: f64,
}

impl Lemmings {
    fn winter_index(&self) -> usize {
        ((self.t.floor() as i32 - FIRST).max(0) as usize).min(years::YEARS - 1)
    }

    fn season(&self) -> f64 {
        self.t - self.t.floor()
    }

    fn depth(&self) -> f32 {
        snow_depth(self.season() as f32)
    }

    /// A point (points) as blocks of the page (x 0..80, y 0..rows × 3).
    fn blocks(&self, p: [f64; 2], ppp: f64) -> (f32, f32) {
        let g = self.glass;
        let x = ((p[0] * ppp) as f32 - g.left) / g.width * W as f32;
        let y = ((p[1] * ppp) as f32 - g.top) / g.height * (self.layout.rows * 3) as f32;
        (x, y)
    }

    /// Blocks back to points.
    fn points(&self, x: f32, y: f32, ppp: f64) -> [f64; 2] {
        let g = self.glass;
        let px = g.left + x / W as f32 * g.width;
        let py = g.top + y / (self.layout.rows * 3) as f32 * g.height;
        [px as f64 / ppp, py as f64 / ppp]
    }

    fn relayout(&mut self, ctx: &Ctx) {
        let (rows, glass) = glass(ctx.width, ctx.height);
        self.glass = glass;
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        if rows != self.layout.rows {
            self.layout = Layout::new(rows);
            self.page = Page::new(rows);
            self.cells = vec![[Cell::default(); COLS]; rows];
            self.wanted = vec![0; rows * 3 * W];
            self.cursor = 0;
            // a new set warms up with its whole page at once
            self.owed = rows as f64;
        }
        self.drawn_flash = None;
    }

    fn press(&mut self, ctx: &mut Ctx, p: [f64; 2]) {
        let (x, y) = self.blocks(p, ctx.ppp);
        let g = self.layout.heights();
        let surface = g.surface(self.depth());
        let pan = (x / W as f32 * 2.0 - 1.0).clamp(-1.0, 1.0);
        self.sound.0.at.set(pan);
        if y < g.top || y >= (self.layout.chart0 * 3) as f32 || !(0.0..W as f32).contains(&x) {
            return;
        }
        if y < surface - 0.5 {
            self.life.call_owl(x);
            self.sound.0.hoot.add(1.0);
        } else {
            let d = (g.ground - 1.0 - y) / life::STOREY;
            if self.life.holes.len() >= 8 {
                self.life.holes.remove(0);
            }
            self.life.holes.push(Hole {
                x,
                depth: 0.0,
                aim: (y - surface + 1.0).max(1.0),
                age: 0.0,
                held: true,
            });
            self.life.startle(x, d.max(0.0), 12.0);
            self.sound.0.press.add(1.0);
            self.sound.0.squeak.add(1.0);
        }
        ctx.haptic();
    }

    fn let_go(&mut self) {
        for h in &mut self.life.holes {
            h.held = false;
        }
    }

    /// Runs the page's clock: dragged, or drifting to the winter's rest.
    fn run_time(&mut self, dt: f64) {
        if self.fingers.iter().any(|f| f.dragging) {
            return;
        }
        let f = self.season();
        let base = self.t.floor();
        let aim = if f <= REST {
            base + REST
        } else {
            base + 1.0 + REST
        };
        let aim = aim.min(LAST as f64 + REST);
        let gap = aim - self.t;
        if gap > 0.0 {
            self.t +=
                (gap * 0.9 + 0.01).min(gap) * dt.min(0.1) * if gap > 0.02 { 1.0 } else { 0.3 };
        }
    }

    /// The lemmings on the plateau now: the model's, less what the owls have taken this winter (the page
    /// draws at most `life::MOST` of them).
    fn population(&self) -> usize {
        let n = self.years.lemmings(self.t);
        let all = if n > 0.4 {
            ((n * 1.2).round() as usize).max(1)
        } else {
            0
        };
        all.saturating_sub(self.life.taken)
    }

    fn step(&mut self, dt: f32) {
        let k = self.winter_index();
        let w = self.years.winters[k];
        let depth = self.depth();
        let f = self.season() as f32;
        let snow = depth > 0.05;
        if self.life.taken_in != k {
            self.life.taken = 0;
            self.life.taken_in = k;
        }
        let n = self.years.lemmings(self.t);
        let lem = self.population();
        let g = self.layout.heights();
        self.life.band = g.band;
        self.life.under = (g.ground - g.surface(depth)) / life::STOREY;
        let stoats = if self.years.on[years::STOATS] {
            (w.stoats * 1.4).round() as usize
        } else {
            0
        };
        for _ in 0..3 {
            self.life.census(lem, stoats, snow);
        }
        let iced_now = w.iced && snow && f > 0.12;
        self.life.ice = if iced_now {
            (self.life.ice + dt * 0.35).min(1.0)
        } else {
            0.0
        };
        if self.life.ice > 0.0 {
            let ice = self.life.ice;
            let rng = &mut self.life.rng;
            self.life
                .lemmings
                .retain(|l| !(l.x / W as f32 <= ice && rng.f() < dt * 0.5));
        }
        self.life.settle(snow);
        self.life.step(dt, snow);
        let owls = if n > 20.0 {
            2
        } else if n > 8.0 {
            1
        } else {
            0
        };
        self.life.owls_for(owls);
        self.life
            .step_owls(dt, (g.ground - g.surface(depth)).max(0.0));
        let summer = (0.77..0.95).contains(&f);
        self.life
            .step_skuas(dt, if summer && n > 8.0 { 2 } else { 0 });
        self.hear(n, snow);
    }

    fn hear(&mut self, n: f32, snow: bool) {
        let h = std::mem::take(&mut self.life.heard);
        let e = &self.sound.0;
        e.squeak.add((h.squeaks.min(1)) as f32);
        e.catch.add(h.catches as f32);
        e.hoot.add(h.hoots as f32);
        e.plunge.add(h.plunges as f32);
        e.call.add(h.calls.min(1) as f32);
        e.lemmings
            .set(((n.max(0.3) / 0.3).ln() / (120.0f32 / 0.3).ln()).clamp(0.0, 1.0));
        e.running.set((h.running / 12.0).min(1.0));
        e.hunting.set((h.hunting / 3.0).min(1.0));
        e.wind.set(if snow { 0.8 } else { 0.35 });
    }

    /// The picture wanted this moment, over the whole page.
    fn paint(&mut self) {
        let k = self.winter_index();
        let w = self.years.winters[k];
        let m = Moment {
            depth: self.depth(),
            iced: w.iced,
            winter: k,
            drift: (self.now * 0.35) as f32 % 1000.0,
        };
        let mut c = Canvas {
            px: &mut self.wanted,
            rows: self.layout.rows,
        };
        scene::paint_land(&mut c, &self.layout, &self.life, &m);
        sprites::paint_life(&mut c, &self.layout, &self.life, &m);
        scene::paint_chart(&mut c, &self.layout, &self.years, k);
    }

    /// The text rows as they stand now.
    fn words(&mut self) {
        let year = self.t.floor() as i32;
        // while the set looks for the page, the header shows the pages going by
        let rolling = (!self.arrived && self.rolling < SEARCH)
            .then(|| 580 + (self.rolling / SEARCH * 25.0) as u32);
        let clock = 13.0 * 3600.0 + 4.0 * 60.0 + 32.0 + self.now;
        let season = self.season();
        page::header(&mut self.page, year, season, clock, rolling);
        page::title(&mut self.page, year, season);
        page::axis(&mut self.page, &self.layout, year);
        let peak = self.years.is_peak(self.winter_index());
        let n = Numbers {
            lemmings: self.population(),
            stoats: self.life.stoats.len(),
            owls: self.life.owls.len(),
            iced: self.life.ice > 0.0,
            peak,
        };
        page::foot(&mut self.page, &self.layout, &n);
        self.flag = if n.iced {
            Some("ICED")
        } else if n.peak {
            Some("PEAK")
        } else {
            None
        };
    }

    /// Decodes the header row alone (the rest of the page still to come), the cursor waiting below it.
    fn header_only(&mut self) {
        teletext::decode_row(&self.page.bytes[0], &mut self.cells[0]);
        for c in 0..COLS {
            self.texels[c] = self.cells[0][c].texel();
        }
        self.cursor = self.cursor.max(1);
        self.uploaded = false;
    }

    /// Sends the rows owed: each written (the picture's rows by the editor's search, the words as set) and
    /// decoded on arrival.
    fn transmit(&mut self, rows_owed: usize) {
        let l = self.layout;
        for _ in 0..rows_owed.min(l.rows) {
            let r = self.cursor;
            self.cursor = (r + 1) % l.rows;
            self.arrived |= self.cursor == 0;
            let picture = (l.scene0..l.foot0()).contains(&r);
            if picture {
                let row = &self.wanted[r * 3 * W..(r + 1) * 3 * W];
                self.enc.row(row, &mut self.page.bytes[r]);
                if r == l.chart0 + 1 {
                    page::flag(&mut self.page, r, self.flag);
                }
            }
            if r > 0 && self.cells[r - 1].iter().any(|c| c.half == 1) {
                let above = self.cells[r - 1];
                teletext::lower_row(&above, &mut self.cells[r]);
            } else {
                teletext::decode_row(&self.page.bytes[r], &mut self.cells[r]);
            }
            for c in 0..COLS {
                self.texels[r * COLS + c] = self.cells[r][c].texel();
            }
            self.uploaded = false;
        }
    }
}

impl Toy for Lemmings {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready() & self.crt.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let years = Years::new(SEED);
        // the opening winter: the fullest February of the regular years
        let start = (1972..1994)
            .max_by(|&a, &b| {
                years
                    .lemmings(a as f64 + REST)
                    .total_cmp(&years.lemmings(b as f64 + REST))
            })
            .unwrap_or(1975);
        let (rows, glass) = glass(ctx.width, ctx.height);
        let raster = raster_texture(ctx);
        let crt = camera(ctx, &raster);
        let field = Field::new(
            &ctx.gpu,
            "lemmings-page",
            [COLS as u32, MAX_ROWS as u32],
            &format!("{}{}", include_str!("rom.wgsl"), include_str!("page.wgsl")),
            None,
        );
        let mut toy = Lemmings {
            years,
            life: Life::new(SEED ^ 0x0BAD_5EED),
            t: start as f64 + REST - 0.05,
            page: Page::new(rows),
            cells: vec![[Cell::default(); COLS]; rows],
            texels: vec![[0.0; 4]; COLS * MAX_ROWS],
            wanted: vec![0; rows * 3 * W],
            enc: Encoder::default(),
            layout: Layout::new(rows),
            glass,
            field,
            crt,
            raster,
            cursor: 0,
            owed: 0.0,
            uploaded: false,
            drawn_flash: None,
            sound: Sound::default(),
            fingers: Vec::new(),
            now: 0.0,
            acc: 0.0,
            rolling: 0.0,
            arrived: false,
            flag: None,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
        };
        // the opening: a lemming winter already under way, its page already on the set
        for _ in 0..50 {
            toy.step(STEP as f32);
        }
        toy.paint();
        toy.words();
        toy.header_only();
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.relayout(ctx);
        self.fingers.clear();
        self.let_go();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    start: p,
                    at: p,
                    dragging: false,
                });
                self.press(ctx, p);
            }
            Phase::Move => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = &mut self.fingers[i];
                let dx = p[0] - f.at[0];
                f.at = p;
                if !f.dragging && (p[0] - f.start[0]).abs() > 12.0 {
                    f.dragging = true;
                    self.let_go();
                }
                if self.fingers[i].dragging {
                    let lo = FIRST as f64 + 0.05;
                    let hi = LAST as f64 + 0.95;
                    self.t = (self.t + dx / PT_PER_YEAR).clamp(lo, hi);
                }
            }
            _ => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.is_empty() {
                    self.let_go();
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.now = if t.is_finite() { t } else { self.now };
        let before = self.t.floor() as i32;
        self.run_time(dt);
        self.rolling += dt;
        let after = self.t.floor() as i32;
        if after != before {
            if self
                .years
                .is_peak(((after - FIRST).max(0) as usize).min(years::YEARS))
            {
                self.sound.0.long_pip.add(1.0);
            } else {
                self.sound.0.pip.add(1.0);
            }
        }
        self.acc = (self.acc + dt).min(STEP * 6.0);
        while self.acc >= STEP {
            self.acc -= STEP;
            self.step(STEP as f32);
        }
        self.paint();
        self.words();
        let hz = if !self.arrived && self.rolling < SEARCH {
            // only the header, rolling, until the page comes round
            self.header_only();
            0.0
        } else if !self.arrived {
            self.header_only();
            ARRIVING_ROWS_HZ
        } else if self.motion {
            ROWS_HZ
        } else {
            STILL_ROWS_HZ
        };
        self.owed = (self.owed + dt * hz).min(self.layout.rows as f64 * 2.0);
        let n = self.owed.floor();
        self.owed -= n;
        self.transmit(n as usize);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let shown = !self.motion || (self.now % FLASH_PERIOD) < FLASH_PERIOD * 0.75;
        if !self.uploaded || self.drawn_flash != Some(shown) {
            if !self.uploaded {
                self.field.upload(&ctx.gpu, &self.texels);
                self.uploaded = true;
            }
            let params = BackdropParams {
                time: 0.0,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    shown as u8 as f32,
                    self.layout.rows as f32,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ],
            };
            let size = [480, (MAX_ROWS * 20) as u32];
            self.field
                .render(&ctx.gpu, &mut enc, &self.raster, size, &params, true);
            self.drawn_flash = Some(shown);
        }
        let g = self.glass;
        let params = BackdropParams {
            time: self.now as f32 % 1000.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                g.left,
                g.top,
                g.width,
                g.height,
                (self.layout.rows * 20) as f32,
                ctx.ppp as f32,
                (MAX_ROWS * 20) as f32,
                0.0,
            ],
        };
        self.crt
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: Vec<&str> = self
            .years
            .on
            .iter()
            .map(|&b| if b { "1" } else { "0" })
            .collect();
        Some(format!("{:.4};{}", self.t, on.join(",")))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut parts = saved.trim().split(';');
        if let Some(t) = parts.next().and_then(|s| s.parse::<f64>().ok()) {
            if t.is_finite() {
                self.t = t.clamp(FIRST as f64 + 0.05, LAST as f64 + 0.95);
            }
        }
        if let Some(on) = parts.next() {
            let flags: Vec<bool> = on.split(',').map(|s| s == "1").collect();
            if flags.len() == self.years.on.len() {
                self.years.on.copy_from_slice(&flags);
                self.years.run_from(0);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = self.layout.heights();
        let k = self.ppp;
        let surface = g.surface(1.0);
        vec![
            (
                "snow".into(),
                self.points(40.0, (surface + g.ground) * 0.5 - 2.0, k),
            ),
            ("runs".into(), self.points(30.0, g.ground - 2.0, k)),
            (
                "sky".into(),
                self.points(52.0, g.top + (g.horizon - g.top) * 0.35, k),
            ),
            (
                "chart".into(),
                self.points(40.0, (self.layout.chart0 * 3 + 4) as f32, k),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 400.0])
        };
        let runs = at("runs");
        let chart = at("chart");
        Some(info::Demo::new(
            "Lemmings under the snow. Press in, or drag.",
            vec![
                info::Stroke::tap(0.4, runs),
                info::Stroke::drag(
                    1.8,
                    1.8,
                    [chart[0] - 120.0, chart[1]],
                    [chart[0] + 120.0, chart[1]],
                ),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Ceefax",
            maker: "BBC",
            place: "London",
            year: 1974,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Norway lemmings winter in runs under the snow at Finse, and breed there.",
            "What ends a lemming year? Stoats hunting in the runs, or rain that freezes on the ground.",
            "Press into the snow, or the sky. Drag to run the years.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&years::RULES, &self.years.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if i < self.years.on.len() && self.years.on[i] != on {
            self.years.on[i] = on;
            self.years.run_from(self.winter_index());
        }
    }
}

fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Ceefax",
            "BBC, London, from 1974",
            "Pages sent as codes between the frames of the picture; the set drew them in 40 columns and seven colours.",
        )
        .see(
            "See a 1974 teletext set at the Science Museum",
            "https://collection.sciencemuseumgroup.org.uk/objects/co8068339/gec-prototype-teletext-television-receiver-1974",
        ),
        Exhibit::sound(
            "The BBC Radiophonic Workshop",
            "BBC, London, from 1958",
            "Oscillators and tape, played back at other speeds to change their pitch.",
        )
        .see(
            "Read about the Workshop",
            "https://blog.sciencemuseum.org.uk/bbc-radiophonic-workshop/",
        ),
        Exhibit::real(
            "The lemming cycle",
            "Kausrud and others, Nature, 2008",
            "Loose snow leaves a warm space at the ground. Milder winters ice it, and at one site in Norway no peak had come since 1994.",
        )
        .see(
            "Read about the study",
            "https://www.sciencenews.org/article/climate-change-stifling-lemmings",
        ),
        Exhibit::place(
            "Finse, Hardangervidda, Norway",
            "1,222 m, on the Bergen Line",
            "No road reaches it; the train stops all winter, beside a research station that studies the plateau.",
        )
        .see(
            "Read about the research station",
            "https://www.finse.uio.no/",
        ),
    ]
}

toy_kit::ios_shell!(Lemmings);
