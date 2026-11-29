//! The Quake (a working title): the magnitude 5.0 earthquake 12.8 km under Santa Monica Bay, 5 km southwest
//! of Manhattan Beach, at 9:30 AM PT on November 28, 2026 (USGS ci41581136), and the day's aftershocks,
//! seen from above the Los Angeles basin through a Rutt/Etra scan processor (`scan.rs`). The ground and the
//! city's lights lift the scan lines; the quake's two waves cross them at their real speeds, in real time,
//! each place swinging as hard as the people there reported feeling it (`quake.rs`).
//!
//! A tap stands you somewhere and the quake begins again: first the P wave's quick jolt reaches you, then the
//! S wave's roll, and the farther away you stand, the longer between them (about 8 km for each second). A
//! shake of the phone brings the next aftershock, in the order they came. Left alone, the mainshock and its
//! aftershocks come round in turn.

pub mod quake;
pub mod scan;
pub mod sound;

use quake::{felt, Data, Running, Sheet, RULES, VP, VS};
use toy_kit::gpu::textures::{decode, Texture};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is (lon, lat): the epicentre, under Santa Monica Bay.
pub const PLACE: (f64, f64) = (-118.46, 33.857);
/// What the screen shows: its centre (lon, lat), and at least this much (km wide, km high).
const CENTRE: (f64, f64) = (-118.36, 33.97);
const SPAN: [f64; 2] = [46.0, 95.0];
/// The raster: points between lines, and how far a full signal lifts a line (in line spacings).
const SPACING_PT: f64 = 6.5;
const DEPTH: f64 = 5.5;
/// When the mainshock first begins (s), how long after it the aftershocks start, and between them.
const FIRST: f64 = 1.0;
const AFTER_MAIN: f64 = 26.0;
const BETWEEN: f64 = 9.0;
/// The phosphor and the rescan camera's lag together: how long a trace lingers (s).
const LAG: f64 = 0.05;

pub struct Quake {
    data: Data,
    sheet: Sheet,
    scan: scan::Scan,
    sound: sound::Sound,
    /// The quakes whose waves are still crossing, and for each whether its P and S have reached the finger.
    running: Vec<(Running, [bool; 2])>,
    /// The sequence: which comes next (0 the mainshock, then the aftershocks), and when.
    next: usize,
    next_at: f64,
    /// When the last mainshock began.
    main_t0: Option<f64>,
    /// Where a finger stands (km east, north of the epicentre), and since when.
    spot: Option<([f64; 2], f64)>,
    on: [bool; 3],
    t: f64,
    dt: f64,
    size_pt: [f64; 2],
    ppp: f64,
    reduce_motion: bool,
}

impl Quake {
    /// The view: its centre (km from the epicentre) and km a point.
    fn view(&self) -> ([f64; 2], f64) {
        let c = quake::km(&self.data, CENTRE.0, CENTRE.1);
        let kpp = (SPAN[0] / self.size_pt[0]).max(SPAN[1] / self.size_pt[1]);
        (c, kpp)
    }

    /// The input camera's signal at a place (0..1): the ground's height and the lights.
    fn signal(&self, k: [f64; 2]) -> f64 {
        let (u, v) = quake::uv(&self.data, k);
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return 0.0;
        }
        (0.7 * self.sheet.at(u, v, 0) + 0.3 * self.sheet.at(u, v, 1).powf(0.8)).min(1.0)
    }

    /// The place under a point on the screen: the lines are lifted by the ground, so the place drawn at
    /// a point lies a little below it; found by a few steps.
    fn place_at(&self, p: [f64; 2]) -> [f64; 2] {
        let (c, kpp) = self.view();
        let lift = DEPTH * SPACING_PT;
        let mut y = p[1];
        for _ in 0..4 {
            let k = [
                c[0] + (p[0] - self.size_pt[0] * 0.5) * kpp,
                c[1] + (self.size_pt[1] * 0.5 - y) * kpp,
            ];
            y = p[1] + self.signal(k) * lift;
        }
        [
            c[0] + (p[0] - self.size_pt[0] * 0.5) * kpp,
            c[1] + (self.size_pt[1] * 0.5 - y) * kpp,
        ]
    }

    /// Starts quake `i` of the sequence (0 the mainshock) now.
    fn begin(&mut self, i: usize) {
        let s = if i == 0 {
            self.data.mainshock.clone()
        } else {
            self.data.aftershocks[i - 1].clone()
        };
        if i == 0 {
            self.main_t0 = Some(self.t);
        }
        self.running.retain(|r| !r.0.gone(self.t));
        if self.running.len() >= 4 {
            self.running.remove(0);
        }
        self.running
            .push((Running::new(&self.data, &s, self.t), [false; 2]));
        self.next = (i + 1) % (self.data.aftershocks.len() + 1);
        self.next_at = self.t + if i == 0 { AFTER_MAIN } else { BETWEEN };
        if self.next == 0 {
            self.next_at = self.t + AFTER_MAIN * 0.6;
        }
    }

    /// The alert's glow (0..1): rising as the message goes out, then fading.
    fn alert(&self) -> f64 {
        let Some(t0) = self.main_t0 else { return 0.0 };
        if !self.on[2] {
            return 0.0;
        }
        let a = self.t - t0 - self.data.alert_s;
        if a < 0.0 {
            return 0.0;
        }
        (a / 0.15).min(1.0) * (-a / 0.8).exp()
    }

    /// The listener: where the finger stands, else the screen's middle.
    fn listener(&self) -> [f64; 2] {
        self.spot.map(|s| s.0).unwrap_or_else(|| self.view().0)
    }

    /// The finger's feel: a tick as the P wave reaches it, a thud (or less, farther off) as the S wave does.
    fn feel(&mut self, ctx: &mut Ctx) {
        let Some((p, _)) = self.spot else { return };
        let (sheet, data, t) = (&self.sheet, &self.data, self.t);
        for (q, got) in &mut self.running {
            let r = q.r(p);
            let (u, v) = quake::uv(data, p);
            let (seen, alone) = (quake::pgv(sheet.at(u, v, 2)), quake::pgv(sheet.at(u, v, 3)));
            let strength = if self.on[0] { seen } else { alone } * q.scale / quake::PGV_TOP;
            if !got[0] && t - q.t0 > r / VP {
                got[0] = true;
                if self.on[1] && strength > 0.02 {
                    ctx.feel(Haptic::Tick);
                }
            }
            if !got[1] && t - q.t0 > r / VS + quake::delay(seen, alone, self.on[0]) {
                got[1] = true;
                ctx.feel(match strength {
                    s if s > 0.25 => Haptic::Thud,
                    s if s > 0.08 => Haptic::Firm,
                    _ => Haptic::Soft,
                });
            }
        }
    }

    fn uniform(&self, ctx: &Ctx) -> scan::Uniform {
        let (c, kpp) = self.view();
        let ppp = ctx.ppp as f32;
        let sp = (SPACING_PT * ctx.ppp) as f32;
        let (w, h) = (ctx.width as f32, ctx.height as f32);
        let [x0, y0, x1, y1] = {
            let d = &self.data;
            let a = quake::km(d, d.bbox[0], d.bbox[1]);
            let b = quake::km(d, d.bbox[2], d.bbox[3]);
            [a[0], a[1], b[0], b[1]]
        };
        let mut u = scan::Uniform {
            screen: [w, h, ppp, (self.t % 3600.0) as f32],
            raster: [sp, 0.0, 0.0, sp * DEPTH as f32],
            view: [c[0] as f32, c[1] as f32, (kpp / ctx.ppp) as f32, 0.10],
            sheet: [x0 as f32, y1 as f32, (x1 - x0) as f32, (y1 - y0) as f32],
            on: [
                self.on[0] as u8 as f32,
                self.on[1] as u8 as f32,
                0.0,
                (-self.dt / LAG).exp() as f32,
            ],
            ..Default::default()
        };
        let (lines, samples) = self.raster(ctx);
        u.raster[1] = lines as f32;
        u.raster[2] = samples as f32;
        if let Some((p, since)) = self.spot {
            let k = ((self.t - since) / 0.3).min(1.0);
            u.spot = [p[0] as f32, p[1] as f32, k as f32, 0.0];
        } else {
            u.spot = [1e6, 1e6, 0.0, 0.0];
        }
        u.spot[3] = self.alert() as f32;
        for i in 0..4 {
            u.ev[i] = [-1.0, 0.0, 0.0, 0.0];
        }
        for (i, (q, _)) in self.running.iter().enumerate().take(4) {
            u.ev[i] = [(self.t - q.t0) as f32, q.scale as f32, q.depth as f32, 0.0];
            u.evp[i] = [q.at[0] as f32, q.at[1] as f32, 0.0, 0.0];
        }
        let poly: Vec<[f64; 2]> = self
            .data
            .alert_polygon
            .iter()
            .take(8)
            .map(|p| quake::km(&self.data, p[0], p[1]))
            .collect();
        for (i, p) in poly.iter().enumerate() {
            u.poly[i / 2][(i % 2) * 2] = p[0] as f32;
            u.poly[i / 2][(i % 2) * 2 + 1] = p[1] as f32;
        }
        u
    }

    /// The raster: lines (enough to fill the screen when lifted from below it) and samples a line.
    fn raster(&self, ctx: &Ctx) -> (u32, u32) {
        let sp = SPACING_PT * ctx.ppp;
        let lines = ((ctx.height as f64 + sp * (DEPTH + 4.0)) / sp).ceil() as u32;
        let samples = (ctx.width / 2).clamp(64, 720);
        (lines, samples)
    }
}

impl Toy for Quake {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let data: Data = serde_json::from_slice(&ctx.assets.read("quake.json")?)?;
        let px = decode(&ctx.assets.read("quake-la.png")?, 4)?;
        let tex = Texture::flat(&ctx.gpu, "quake sheet", &px);
        let site = Texture::flat(
            &ctx.gpu,
            "quake site",
            &decode(&ctx.assets.read("quake-site.png")?, 4)?,
        );
        let sheet = Sheet {
            w: px.width as usize,
            h: px.height as usize,
            rgba: px.data,
        };
        let mut q = Quake {
            data,
            sheet,
            scan: scan::Scan::new(&ctx.gpu, tex.view, site.view),
            sound: sound::Sound::default(),
            running: Vec::new(),
            next: 0,
            next_at: FIRST,
            main_t0: None,
            spot: None,
            on: [true; 3],
            t: 0.0,
            dt: 1.0 / 60.0,
            size_pt: ctx.points(),
            ppp: ctx.ppp,
            reduce_motion: ctx.reduce_motion,
        };
        q.next_at = FIRST;
        Ok(q)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.ppp = ctx.ppp;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Phase::Down {
            return;
        }
        let k = self.place_at([e.x, e.y]);
        self.spot = Some((k, self.t));
        ctx.haptic();
        // the quake begins again from where you stand: the waves already out are put away, so none is felt twice
        self.running.clear();
        self.begin(0);
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        let i = if self.next == 0 { 1 } else { self.next };
        ctx.feel(Haptic::Firm);
        self.begin(i);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.dt = dt.clamp(0.0, 0.1);
        if t >= self.next_at {
            self.begin(self.next);
        }
        self.running.retain(|r| !r.0.gone(t));
        self.feel(ctx);
        let l = self.listener();
        let mut s = 0.0f64;
        for (q, _) in &self.running {
            // the rumble follows the shaking's envelope here: the swing's size a little either side of now
            let a = (0..4)
                .map(|i| felt(&self.sheet, &self.data, q, l, t + i as f64 * 0.11, &self.on).abs())
                .fold(0.0, f64::max);
            s += a;
        }
        let chime = self.alert();
        self.sound.set((s * 2.0).min(1.0) as f32, chime as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut u = self.uniform(ctx);
        if self.reduce_motion {
            // no afterglow's smear, and the swing halved
            u.on[3] = 0.0;
            for e in &mut u.ev {
                e[1] *= 0.5;
            }
        }
        let (lines, samples) = self.raster(ctx);
        self.scan.draw(
            &ctx.gpu,
            target,
            [ctx.width, ctx.height],
            [samples, lines],
            &u,
        );
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (c, kpp) = self.view();
        // where each place is drawn: lifted by its ground, as `place_at` undoes
        let lift = DEPTH * SPACING_PT;
        let at = |lon: f64, lat: f64| {
            let k = quake::km(&self.data, lon, lat);
            [
                self.size_pt[0] * 0.5 + (k[0] - c[0]) / kpp,
                self.size_pt[1] * 0.5 - (k[1] - c[1]) / kpp - self.signal(k) * lift,
            ]
        };
        vec![
            ("manhattan-beach".into(), at(-118.41, 33.885)),
            ("downtown".into(), at(-118.244, 34.052)),
            ("san-fernando".into(), at(-118.45, 34.22)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "LA's quake of November 28. Tap to stand there.",
            vec![info::Stroke::tap(0.5, [s[0] * 0.72, s[1] * 0.40])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Rutt/Etra Scan Processor",
            maker: "Steve Rutt and Bill Etra",
            place: "New York",
            year: 1973,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "The magnitude 5.0 under Santa Monica Bay, 9:30 AM, November 28, 2026.",
                "Two waves leave at once: a quick jolt, then the roll. Count the seconds between them: each is about 8 km.",
                "Each place swings as hard as people there said it shook. Tap to stand somewhere; shake for aftershocks.",
            ],
            "",
        ))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
            // show the difference at once: the mainshock again, alone
            self.running.clear();
            self.begin(0);
        }
    }
}

toy_kit::ios_shell!(Quake);
