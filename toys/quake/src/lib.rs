//! The Quake (a working title): earthquakes under the Los Angeles basin, seen from above it through a Rutt/Etra
//! scan processor (`scan.rs`). The ground and the city's lights lift the scan lines; each quake's two waves
//! cross them at their real speeds, in real time, each place swinging as hard as a quake that size, that far
//! off, shakes ground like its own (`quake.rs`).
//!
//! A finger held down tears a fault under it: the longer it holds, the longer the tear and the bigger the
//! quake (about a second for a magnitude 5, five for a 6, twenty for a 7); let go and the tear stops. A big
//! quake brings its aftershocks, as many and as soon as California's sequences do, a day of them passing in
//! a day's worth of hours as seconds; a shake of the phone brings the next one now. A tap stands you
//! somewhere and the last quake begins again: first the P wave's quick jolt reaches you, then the S wave's
//! roll. Left alone, the basin's great quakes of the last century come round in turn.

pub mod quake;
pub mod scan;
pub mod sound;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod away_tests;

use quake::{felt, After, Data, Rng, Running, Sheet, RULES, VP, VS};
use scan::EVENTS;
use toy_kit::gpu::textures::{decode, Texture};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is (lon, lat): the middle of the basin's quakes, under Santa Monica Bay.
pub const PLACE: (f64, f64) = (-118.46, 33.857);
/// What the screen shows: its centre (lon, lat), and at least this much (km wide, km high).
/// A finger down this long (s) is holding the fault, and is heard; a tap is quicker.
const HELD_S: f64 = 0.15;
const CENTRE: (f64, f64) = (-118.36, 33.97);
const SPAN: [f64; 2] = [46.0, 95.0];
/// The raster: points between lines, and how far a full signal lifts a line (in line spacings).
const SPACING_PT: f64 = 6.5;
const DEPTH: f64 = 5.5;
/// When the first quake begins (s), and how long after one stops the next of the great ones comes.
const FIRST: f64 = 1.0;
const BETWEEN: f64 = 30.0;
/// How long a finger stays still before the ground under it tears (s), and how far it may wander first (pt).
const HOLD_S: f64 = 0.3;
const WANDER_PT: f64 = 12.0;
/// A tear a finger starts: how deep (km), and the way it runs (degrees east of north: the basin's grain, its
/// faults running mostly west-northwest; SOURCES.md).
const HOLD_DEPTH: f64 = 10.0;
const HOLD_STRIKE: f64 = 300.0;
/// How long after its tear stops a mainshock keeps the line at the top (s): its roll is crossing the basin.
const MAIN_LINE_S: f64 = 12.0;
/// The phosphor and the rescan camera's lag together: how long a trace lingers (s).
const LAG: f64 = 0.05;
/// A step of the shell's clock longer than this (s) is time the toy was away (the app in the background, its
/// card put back): it waits for it.
const AWAY_S: f64 = 0.5;

/// What the quiet line at the top says of the latest quake.
#[derive(Clone, Copy)]
enum Caption {
    /// One of the great quakes (its place in the history).
    Great(usize),
    /// One a finger tore.
    Torn,
    Aftershock,
}

/// A finger down: where (pt), since when, and the quake it is tearing (its start), once it is.
#[derive(Clone, Copy)]
struct Hold {
    /// The finger's id: only its own moves and lift count.
    id: u64,
    at: [f64; 2],
    since: f64,
    quake: Option<f64>,
    /// The last whole magnitude felt under the finger.
    felt: i32,
}

pub struct Quake {
    data: Data,
    /// The sheet's pixels on the CPU and the scan processor (its two pictures and three pipelines), made
    /// on a thread of their own while the toy opens (`made`, then these).
    sheet: Sheet,
    scan: Option<scan::Scan>,
    made: Option<toy_kit::later::Later<anyhow::Result<(Sheet, scan::Scan)>>>,
    ears: std::sync::Arc<sound::Ears>,
    /// The quakes whose waves are still crossing, and for each whether its P and S have reached the finger.
    running: Vec<(Running, [bool; 2])>,
    /// The aftershocks still to come: when (the toy's seconds), and what.
    pending: Vec<(f64, After)>,
    rng: Rng,
    /// The great quakes: which comes next, and when.
    next: usize,
    next_at: f64,
    /// The last quake that was not an aftershock: a tap begins it again, a shake brings its aftershocks.
    last: Option<Running>,
    hold: Option<Hold>,
    /// The latest quake (its start) and what the line at the top calls it.
    caption: Option<(f64, Caption)>,
    /// What the line calls the last mainshock, for when it begins again.
    last_kind: Caption,
    /// Where a finger stands (km east, north of the origin), and since when.
    spot: Option<([f64; 2], f64)>,
    on: [bool; 4],
    t: f64,
    /// Whether `t` is a frame's yet (before the first update it is no time the shell gave).
    ran: bool,
    dt: f64,
    size_pt: [f64; 2],
    ppp: f64,
    reduce_motion: bool,
}

impl Quake {
    /// The view: its centre (km from the origin) and km a point.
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

    /// Sets a quake going now (its `t0` is the toy's now). A mainshock (not an aftershock) becomes the last,
    /// and if its tear's length is known, its aftershocks are set to come.
    fn begin(&mut self, mut q: Running, main: bool) {
        q.t0 = self.t;
        let t = self.t;
        self.running.retain(|r| !r.0.gone(t));
        while self.running.len() >= EVENTS {
            // the oldest aftershock makes way; else the oldest quake that is neither the last nor held
            let last = self.last.map(|l| l.t0);
            let i = self
                .running
                .iter()
                .position(|r| r.0.dur.is_finite() && Some(r.0.t0) != last)
                .or_else(|| self.running.iter().position(|r| r.0.dur.is_finite()))
                .unwrap_or(0);
            self.running.remove(i);
        }
        self.running.push((q, [false; 2]));
        if main {
            self.last = Some(q);
            self.pending.clear();
            if q.dur.is_finite() {
                self.aftershocks(&q);
            }
        }
    }

    /// The aftershocks of a mainshock whose tear has stopped, set to come after it (the switch on).
    fn aftershocks(&mut self, q: &Running) {
        if !self.on[3] {
            return;
        }
        let half = q.len(q.dur) * 0.5;
        let a = [q.at[0] - q.dir[0] * half, q.at[1] - q.dir[1] * half];
        let b = [q.at[0] + q.dir[0] * half, q.at[1] + q.dir[1] * half];
        let strike = q.dir[0].atan2(q.dir[1]).to_degrees();
        let end = q.t0 + q.dur;
        self.pending = quake::aftershocks(q.final_mag(self.t), a, b, strike, &mut self.rng)
            .into_iter()
            .map(|s| (end + s.dt, s))
            .collect();
    }

    /// The next of the basin's great quakes, now.
    fn great(&mut self) {
        let s = self.data.history[self.next % self.data.history.len()].clone();
        let at = quake::km(&self.data, s.lon, s.lat);
        let q = Running::new(at, s.depth_km, s.mag, s.strike, self.t);
        self.last_kind = Caption::Great(self.next % self.data.history.len());
        self.caption = Some((self.t, self.last_kind));
        self.next = (self.next + 1) % self.data.history.len();
        self.next_at = self.t + q.dur + BETWEEN;
        self.begin(q, true);
    }

    /// The last quake again (or, before any, the next great one), from the start.
    fn again(&mut self) {
        self.running.clear();
        match self.last {
            Some(q) if q.dur.is_finite() => {
                self.caption = Some((self.t, self.last_kind));
                self.begin(q, true);
            }
            _ => self.great(),
        }
    }

    /// An aftershock takes the line at the top, once its mainshock's roll has passed (until then the line
    /// keeps the mainshock's name, so the waves crossing aren't taken for the aftershock's).
    fn name_aftershock(&mut self, t: f64) {
        if let Some((t0, c)) = self.caption {
            let main = !matches!(c, Caption::Aftershock);
            let rolling = self
                .running
                .iter()
                .any(|r| r.0.t0 == t0 && t - t0 < r.0.dur + MAIN_LINE_S);
            if main && rolling {
                return;
            }
        }
        self.caption = Some((t, Caption::Aftershock));
    }

    /// A finger has held still long enough: the ground under it tears.
    fn tear(&mut self, h: Hold) {
        let at = self.place_at(h.at);
        let mut q = Running::new(at, HOLD_DEPTH, quake::M_MIN, HOLD_STRIKE, self.t);
        q.dur = f64::INFINITY;
        self.last_kind = Caption::Torn;
        self.caption = Some((self.t, Caption::Torn));
        self.begin(q, true);
        self.hold = Some(Hold {
            quake: Some(self.t),
            ..h
        });
        self.next_at = self.next_at.max(self.t + BETWEEN);
    }

    /// The tear a finger holds stops (it let go, or the fault ran out): its length, and so its magnitude, is
    /// now known, and its aftershocks are set to come.
    fn stop(&mut self, t0: f64) {
        let t = self.t;
        let Some(r) = self.running.iter_mut().find(|r| r.0.t0 == t0) else {
            return;
        };
        r.0.dur = (t - t0).max(1e-3);
        let q = r.0;
        self.last = Some(q);
        self.aftershocks(&q);
        self.next_at = self.next_at.max(t + BETWEEN);
    }

    /// The toy was away `gap` seconds: every time it keeps moves on as much, so what was due meanwhile comes
    /// as it would have, not all in the first frame back (every aftershock left, and the next great quake).
    fn wait(&mut self, gap: f64) {
        // (each the same sum, so a quake still finds its own by its start: `held`, `stop`, `alert`)
        for r in &mut self.running {
            r.0.t0 += gap;
        }
        for p in &mut self.pending {
            p.0 += gap;
        }
        self.next_at += gap;
        if let Some(l) = &mut self.last {
            l.t0 += gap;
        }
        if let Some(h) = &mut self.hold {
            h.since += gap;
            h.quake = h.quake.map(|q| q + gap);
        }
        if let Some(c) = &mut self.caption {
            c.0 += gap;
        }
        if let Some(s) = &mut self.spot {
            s.1 += gap;
        }
    }

    /// The quake a finger is tearing now.
    fn held(&self) -> Option<&Running> {
        let t0 = self.hold?.quake?;
        self.running
            .iter()
            .map(|r| &r.0)
            .find(|q| q.t0 == t0 && !q.dur.is_finite())
    }

    /// While a finger tears the ground: a knock for each whole magnitude it passes; and the fault runs out at
    /// the largest.
    fn holding(&mut self, ctx: &mut Ctx) {
        let Some(h) = self.hold else { return };
        if h.quake.is_none() {
            if self.t - h.since >= HOLD_S {
                self.tear(h);
                ctx.feel(Haptic::Tick);
            }
            return;
        }
        let Some(q) = self.held().copied() else {
            return;
        };
        let m = q.mag(self.t - q.t0);
        if m.floor() as i32 > h.felt {
            self.ears.knocks.add(1.0);
            ctx.feel(if m >= 6.0 { Haptic::Thud } else { Haptic::Firm });
            self.hold = Some(Hold {
                felt: m.floor() as i32,
                ..h
            });
        }
        if m >= quake::M_MAX {
            self.stop(q.t0);
            self.hold = None;
        }
    }

    /// The alert: the quake it is for (its slot), the magnitude estimated, and its glow (0..1), rising as the
    /// message goes out a few seconds after the quake began, then fading.
    fn alert(&self) -> Option<(usize, f64, f64)> {
        if !self.on[2] {
            return None;
        }
        let (i, q) = self
            .running
            .iter()
            .enumerate()
            .rev()
            .find(|(_, r)| self.last.is_some_and(|l| l.t0 == r.0.t0))?;
        let q = q.0;
        let a = self.t - q.t0 - self.data.alert_s;
        let m = q.mag(self.t - q.t0);
        if a < 0.0 || m < quake::ALERT_M {
            return None;
        }
        Some((i, m, (a / 0.15).min(1.0) * (-a / 0.8).exp()))
    }

    /// The listener: where the finger stands, else where one tears the ground, else the screen's middle.
    fn listener(&self) -> [f64; 2] {
        self.spot
            .map(|s| s.0)
            .or_else(|| self.held().map(|q| q.at))
            .unwrap_or_else(|| self.view().0)
    }

    /// The finger's feel: a tick as the P wave reaches it, a thud (or less, farther off) as the S wave does.
    fn feel(&mut self, ctx: &mut Ctx) {
        let Some((p, _)) = self.spot else { return };
        let (sheet, data, t, on) = (&self.sheet, &self.data, self.t, self.on);
        for (q, got) in &mut self.running {
            let r = q.r(p);
            let strength = quake::strength(sheet, data, q, p, t, on[0]);
            if !got[0] && t - q.t0 > r / VP {
                got[0] = true;
                if on[1] && strength > 0.02 {
                    ctx.feel(Haptic::Tick);
                }
            }
            let ground = if on[0] { sheet.ground(data, p) } else { 1.0 };
            if !got[1] && t - q.t0 > r / VS + quake::delay(ground, on[0]) {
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
        u.spot = match self.spot {
            Some((p, since)) => {
                let k = ((self.t - since) / 0.3).min(1.0);
                [p[0] as f32, p[1] as f32, k as f32, 0.0]
            }
            None => [1e6, 1e6, 0.0, 0.0],
        };
        for e in &mut u.ev {
            *e = [-1.0, 0.0, 0.0, 0.0];
        }
        for (i, (q, _)) in self.running.iter().enumerate().take(EVENTS) {
            let dur = if q.dur.is_finite() { q.dur } else { 1e6 };
            u.ev[i] = [(self.t - q.t0) as f32, dur as f32, q.depth as f32, 0.0];
            u.evp[i] = [
                q.at[0] as f32,
                q.at[1] as f32,
                q.dir[0] as f32,
                q.dir[1] as f32,
            ];
        }
        u.alert = match self.alert() {
            Some((i, m, glow)) => [i as f32, m as f32, glow as f32, 0.0],
            None => [-1.0, 0.0, 0.0, 0.0],
        };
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

impl Quake {
    /// The sheet and the scan processor taken in, once made (waiting for them if they are not yet).
    fn made_now(&mut self) {
        if let Some(mut m) = self.made.take() {
            m.wait();
            // (the pictures are the toy's own, checked by its plans: a broken one is a broken build)
            let (sheet, scan) = m.take().expect("made").expect("quake's pictures");
            self.sheet = sheet;
            self.scan = Some(scan);
        }
    }
}

impl Toy for Quake {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let data: Data = serde_json::from_slice(&ctx.assets.read("quake.json")?)?;
        let (la, site) = (
            ctx.assets.read("quake-la.png")?,
            ctx.assets.read("quake-site.png")?,
        );
        let gpu = ctx.gpu.clone();
        let made = toy_kit::later::Later::new(move || {
            let px = decode(&la, 4)?;
            let tex = Texture::flat(&gpu, "quake sheet", &px);
            let site = Texture::flat(&gpu, "quake site", &decode(&site, 4)?);
            let sheet = Sheet {
                w: px.width as usize,
                h: px.height as usize,
                rgba: px.data,
            };
            Ok((sheet, scan::Scan::new(&gpu, tex.view, site.view)))
        });
        Ok(Quake {
            data,
            sheet: Sheet {
                w: 0,
                h: 0,
                rgba: Vec::new(),
            },
            scan: None,
            made: Some(made),
            ears: Default::default(),
            running: Vec::new(),
            pending: Vec::new(),
            rng: Rng(0x5EE5_1A1C),
            next: 0,
            next_at: FIRST,
            last: None,
            hold: None,
            caption: None,
            last_kind: Caption::Torn,
            spot: None,
            on: [true; 4],
            t: 0.0,
            ran: false,
            dt: 1.0 / 60.0,
            size_pt: ctx.points(),
            ppp: ctx.ppp,
            reduce_motion: ctx.reduce_motion,
        })
    }

    // (its pictures are decoded and its pipelines made on a thread of their own: `made`)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if self.made.as_mut().is_some_and(|m| !m.ready()) {
            return false;
        }
        self.made_now();
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.ppp = ctx.ppp;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                // one finger holds at a time
                if self.hold.is_some() {
                    return;
                }
                self.hold = Some(Hold {
                    id: e.id,
                    at: [e.x, e.y],
                    since: self.t,
                    quake: None,
                    felt: 3,
                });
            }
            Phase::Move => {
                // a finger that wanders before the ground tears is not holding
                if let Some(h) = self.hold.filter(|h| h.id == e.id) {
                    let d = (e.x - h.at[0]).hypot(e.y - h.at[1]);
                    if h.quake.is_none() && d > WANDER_PT {
                        self.hold = None;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.hold.is_none_or(|h| h.id != e.id) {
                    return;
                }
                let Some(h) = self.hold.take() else { return };
                if let Some(t0) = h.quake {
                    self.stop(t0);
                } else if e.phase == Phase::Up {
                    // a tap: stand there, and the last quake begins again
                    self.spot = Some((self.place_at(h.at), self.t));
                    ctx.haptic();
                    self.again();
                    self.next_at = self.next_at.max(self.t + BETWEEN);
                }
            }
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        // while a finger tears the ground, the shake is the tear's own
        if self.held().is_some() {
            return;
        }
        ctx.feel(Haptic::Firm);
        // the next aftershock to come, now; or, with none left, another of the last quake's
        let s = if self.pending.is_empty() {
            let Some(l) = self.last.filter(|l| l.dur.is_finite()) else {
                self.great();
                return;
            };
            let half = l.len(l.dur) * 0.5;
            let a = [l.at[0] - l.dir[0] * half, l.at[1] - l.dir[1] * half];
            let b = [l.at[0] + l.dir[0] * half, l.at[1] + l.dir[1] * half];
            let strike = l.dir[0].atan2(l.dir[1]).to_degrees();
            let mut one = quake::aftershocks(7.0, a, b, strike, &mut self.rng);
            let Some(mut s) = one.pop() else { return };
            // Båth's law: the largest aftershock is on average 1.2 below its mainshock
            s.mag = (l.final_mag(self.t) - 1.2 - self.rng.uniform() * 0.8).max(quake::M_MIN);
            s
        } else {
            self.pending.remove(0).1
        };
        let q = Running::new(s.at, s.depth, s.mag, s.strike, self.t);
        self.name_aftershock(self.t);
        self.begin(q, false);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        if self.ran && t - self.t > AWAY_S {
            self.wait(t - self.t);
        }
        self.ran = true;
        self.t = t;
        self.dt = dt.clamp(0.0, 0.1);
        self.holding(ctx);
        if self.hold.is_none() && t >= self.next_at {
            self.great();
        }
        while self.pending.first().is_some_and(|p| p.0 <= t) {
            let s = self.pending.remove(0).1;
            self.name_aftershock(t);
            self.begin(Running::new(s.at, s.depth, s.mag, s.strike, t), false);
        }
        self.running.retain(|r| !r.0.gone(t));
        self.feel(ctx);
        let l = self.listener();
        let (mut s, mut swing) = (0.0f64, 0.0f64);
        for (q, _) in &self.running {
            // the swing now, signed, as it deflects the lines
            swing += felt(&self.sheet, &self.data, q, l, t, &self.on);
            // the rumble follows the shaking's envelope here: the swing's size a little either side of now
            let a = (0..4)
                .map(|i| felt(&self.sheet, &self.data, q, l, t + i as f64 * 0.11, &self.on).abs())
                .fold(0.0, f64::max);
            s += a;
        }
        let chime = self.alert().map_or(0.0, |a| a.2);
        let e = &self.ears;
        e.energy.set((s * 2.0).min(1.0) as f32);
        // eased as the lines' deflection is (`lines.wgsl`), to its full swing at 1
        let a = swing.abs();
        let eased = (a.min(1.0).powf(0.6) + a.max(1.0).ln()).min(2.5) / 2.5;
        e.swing.set((swing.signum() * eased) as f32);
        e.chime.set(chime as f32);
        // a finger held on the fault, not a tap to stand somewhere: heard once it has stayed a moment
        let holding = self
            .hold
            .is_some_and(|h| h.quake.is_some() || t - h.since > HELD_S);
        e.held.set(if holding { 1.0 } else { 0.0 });
        let torn = self.held().map_or(0.0, |q| q.mag(t - q.t0));
        e.mag.set(torn as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut u = self.uniform(ctx);
        if self.reduce_motion {
            // no afterglow's smear, and the swing halved
            u.on[3] = 0.0;
            u.on[2] = 1.0;
        }
        let (lines, samples) = self.raster(ctx);
        self.made_now();
        let Some(scan) = self.scan.as_mut() else {
            return;
        };
        scan.draw(
            &ctx.gpu,
            target,
            [ctx.width, ctx.height],
            [samples, lines],
            &u,
        );
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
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
            ("long-beach".into(), at(-118.19, 33.77)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Earthquakes under Los Angeles. Hold to tear a fault.",
            vec![info::Stroke::hold(0.5, 2.0, [s[0] * 0.62, s[1] * 0.45])],
        ))
    }

    fn title(&self) -> Option<String> {
        // the latest quake, while its waves are still out: its name and magnitude
        let (t0, c) = self.caption?;
        let q = self.running.iter().map(|r| &r.0).find(|q| q.t0 == t0)?;
        let m = q.final_mag(self.t);
        Some(match c {
            Caption::Great(i) => {
                let s = &self.data.history[i];
                format!("{}, {} · magnitude {:.1}", s.name, s.year, s.mag)
            }
            Caption::Torn => format!("Magnitude {m:.1}"),
            Caption::Aftershock => format!("Aftershock · magnitude {m:.1}"),
        })
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Rutt/Etra Scan Processor",
            maker: "Steve Rutt and Bill Etra",
            place: "New York",
            year: 1973,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "A quake is a fault tearing. Hold: a second makes a 5, five seconds a 6, twenty a 7.",
                "Bigger ones shake harder, farther, longer, slower: a jolt first, then the roll. The rules are above.",
                "Tap to stand somewhere and feel it. Big ones bring aftershocks: shake for the next. Left alone, LA's great quakes come round.",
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
            // show the difference at once: the last quake again
            self.hold = None;
            self.again();
        }
    }
}

toy_kit::ios_shell!(Quake);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("The Rutt/Etra Scan Processor", "Steve Rutt and Bill Etra, New York, 1973", "Video brightness lifts a monitor's scan lines into a landscape of light, filmed again by camera.").at(-73.99, 40.73)
            .see("Read its makers' account", "https://vasulka.org/Kitchen/PDF_Eigenwelt/pdf/136-139.pdf"),
        Exhibit::sound("Soundsize", "Steina and Woody Vasulka, New York, 1974", "A synthesizer's control voltages set both the sound's pitch and the picture's size on the scan processor.").at(-73.99, 40.73)
            .see("Read about it at Electronic Arts Intermix", "https://www.eai.org/titles/soundsize"),
        Exhibit::real("A fault tearing", "Los Angeles basin, California", "A quake's size is how far its fault tears. How hard it shook, thousands tell the USGS.").here()
            .see("See the reports at the USGS", "https://earthquake.usgs.gov/earthquakes/eventpage/ci41581136/dyfi/intensity"),
        Exhibit::place("Wallace Creek, Carrizo Plain", "A dry day; the road is impassable when wet", "You can't visit a quake. Here, though, the San Andreas has moved a creek 430 feet.")
            .see("Plan a visit with the BLM", "https://www.blm.gov/visit/wallace-creek"),
    ]
}
