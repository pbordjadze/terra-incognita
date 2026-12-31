//! Subak (a working title): the rice terraces of Jatiluwih in Tabanan, Bali, fed down one canal, upstream
//! first, on the slopes of Batukaru. It plays Lansing and Kremer's model of the subaks (`sim.rs`): a finger
//! plants a subak's fields, and neighbours who plant together leave the pests nowhere to go after their
//! harvest; but if everyone floods at once, the water runs out before the bottom of the canal. A year is
//! a go of about a minute, its clock the moon crossing the top leaf: a sheaf on every peg of the village's
//! barn is a good year (a notch cut in the barn's beam, a kite flown, and the next year has more subaks, a
//! dry year or pests already in); planthoppers crossing the terraces or the canal stopping partway down is
//! the other kind, shown on the leaf where it happens and marked on the barn's empty peg; a year stands still
//! the moment it is decided, so its cause can be seen. Then a band of soot passes down the book and the next
//! year is cut. Every touch is answered where it lands (`marks.rs`): rings cut there, and on each leaf a drag
//! plants, the bund cut open where it crossed and the water running in.
//!
//! It is drawn as prasi, the pictures of Bali's lontar books: lines cut into boiled palm leaf with a small
//! knife, rubbed with burnt candlenut and wiped (`knife.rs`, `leaf.wgsl`). Each drawing of the film is
//! cut anew, twelve a second, on the leaves of one book laid out down the table (`layout.rs`, `scene.rs`,
//! `rice.rs`). Its sound is the fields' and the village's (`sound.rs`).

pub mod figures;
pub mod knife;
pub mod layout;
pub mod marks;
pub mod rice;
pub mod scene;
pub mod sim;
pub mod sound;
pub mod top;
mod toy_words;

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    toy_words::museum()
}

#[cfg(test)]
mod sim_tests;

use knife::Knife;
use layout::Layout;
use sim::{Event, Kind, Stage, Year};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the terraces of Jatiluwih, Tabanan, Bali (lon, lat).
pub const PLACE: (f64, f64) = (115.128, -8.371);

/// Drawings a second.
const DRAWINGS: f64 = 12.0;

const SHADER: &str = include_str!("leaf.wgsl");

pub struct Subak {
    year: Year,
    /// what the drawing on the leaves shows (the year as it was when it was cut)
    shown: Year,
    level: u32,
    tally: u32,
    /// the go's seed (a new one every year)
    seed: u64,
    on: [bool; 3],
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    lay: Layout,
    drawn: Option<i64>,
    drawing: i64,
    finger: Option<(u64, [f64; 2])>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    sound: sound::Sound,
    /// each field's drought when the last crack was heard
    cracked: [f64; sim::MAX],
    /// the drag's marks on the leaves it planted this year
    marks: Vec<scene::Mark>,
    /// where touches came down (px, when), and the finger's path (px, when)
    rings: Vec<([f64; 2], f64)>,
    trail: Vec<([f64; 2], f64)>,
    /// the year before and its leaves, kept below the band of soot until it passes, and when it began
    old: Option<(Year, Layout, u32)>,
    pass: Option<f64>,
}

/// How long the band of soot takes down the book (s), and how tall it is (of the screen).
const PASS: f64 = 1.7;
const BAND: f64 = 0.17;

impl Subak {
    fn begin(&mut self) {
        self.seed = self.seed.wrapping_add(1);
        let mut y = Year::new(Kind::of(self.level, self.seed), self.seed);
        y.on = self.on;
        self.year = y;
        self.shown.clone_from(&self.year);
        self.cracked = [0.0; sim::MAX];
        self.marks.clear();
        self.relayout();
        self.sound.hit(sound::Hit::Kulkul {
            n: 5,
            gap: 0.42,
            vel: 0.7,
        });
    }

    fn relayout(&mut self) {
        self.lay = Layout::new(
            [self.size[0] as f64, self.size[1] as f64],
            self.ppp,
            self.year.fields.len(),
        );
        self.drawn = None;
    }

    /// Plants the leaf under `p` (px), if there is one to plant; a planted one answers with a note.
    fn plant_at(&mut self, ctx: &mut Ctx, p: [f64; 2], tap: bool) {
        let Some(i) = self.lay.subak_at(p) else {
            if tap {
                // off the terraces: a low note, the leaves' way of saying not there
                self.sound.hit(sound::Hit::Genggong {
                    k: 2.5,
                    vel: 0.3,
                    pan: pan_of(p[0], self.size[0] as f64),
                });
            }
            return;
        };
        if self.year.plant(i, true) {
            ctx.haptic();
            let u = self.lay.subaks[i].local(p).0;
            if self.marks.len() < sim::MAX * 2 {
                self.marks.push(scene::Mark {
                    leaf: i,
                    u,
                    at: self.t,
                });
            }
            self.drawn = None;
        } else if tap {
            self.sound.hit(sound::Hit::Genggong {
                k: harmonic(i),
                vel: 0.3,
                pan: pan_of(p[0], self.size[0] as f64),
            });
        }
    }

    /// The year's events, heard.
    fn hear(&mut self) {
        let w = self.size[0] as f64;
        for e in &self.year.events {
            match *e {
                Event::Planted { i, by_hand } => {
                    let x = self
                        .lay
                        .subaks
                        .get(i)
                        .map_or(w * 0.5, |l| l.at(0.5, 0.5)[0]);
                    self.sound.hit(sound::Hit::Genggong {
                        k: harmonic(i),
                        vel: if by_hand { 0.85 } else { 0.4 },
                        pan: pan_of(x, w),
                    });
                }
                Event::Harvest { end, .. } => self.sound.hit(sound::Hit::Kulkul {
                    n: 1,
                    gap: 0.0,
                    vel: if end == sim::End::Gold { 0.55 } else { 0.25 },
                }),
                Event::Settled { gold } => {
                    if gold {
                        for (j, k) in [6.0, 8.0, 9.0, 10.0, 12.0].iter().enumerate() {
                            self.sound.hit(sound::Hit::Genggong {
                                k: *k,
                                vel: 0.5 + 0.08 * j as f32,
                                pan: -0.6 + 0.3 * j as f32,
                            });
                        }
                        self.sound.hit(sound::Hit::Kulkul {
                            n: 8,
                            gap: 0.3,
                            vel: 0.8,
                        });
                    } else {
                        self.sound.hit(sound::Hit::Genggong {
                            k: 3.0,
                            vel: 0.6,
                            pan: 0.0,
                        });
                        self.sound.hit(sound::Hit::Kulkul {
                            n: 3,
                            gap: 1.1,
                            vel: 0.4,
                        });
                    }
                }
            }
        }
        // a crack heard each time a field dries a little further
        for (i, f) in self.year.fields.iter().enumerate().take(sim::MAX) {
            if f.dry > self.cracked[i] + 0.08 {
                self.cracked[i] = f.dry;
                self.sound.hit(sound::Hit::Crack { vel: 0.7 });
            }
        }
        let y = &self.year;
        let cap = y.kind.cap.max(0.1);
        let ears = &self.sound.ears;
        ears.water.set((y.river / cap) as f32 * 0.9);
        let used: f64 = y.fields.iter().map(|f| f.got * f.need).sum();
        ears.falls
            .set((((y.river - used).max(0.0) + used * 0.5) / cap) as f32);
        ears.rain.set(y.rain_at(y.t) as f32);
        let n = y.fields.len().max(1) as f64;
        let wet: f64 = y.fields.iter().map(|f| f.wet).sum::<f64>() / n;
        ears.frogs.set(wet as f32);
        let pests: f64 = y
            .fields
            .iter()
            .filter(|f| matches!(f.stage(y.t), Stage::Grow | Stage::Ripe))
            .map(|f| f.pests)
            .sum::<f64>()
            / n;
        ears.pests.set(pests as f32);
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let seed = if self.still { 7 } else { d as u64 };
        let front = self.band();
        let mut k = Knife::new(&mut self.painter, self.ppp, seed);
        let x = scene::Extra {
            tally: self.tally,
            t: if self.still { 0.0 } else { self.t },
            marks: &self.marks,
        };
        let before = match (&self.old, front) {
            (Some((y, lay, tally)), Some(f)) => Some(scene::Before {
                year: y,
                lay,
                tally: *tally,
                split: (f - BAND * 0.5) * self.size[1] as f64,
            }),
            _ => None,
        };
        scene::draw(&mut k, &self.lay, &self.shown, &x, before.as_ref());
        marks::touches(&mut k, &self.rings, &self.trail, self.t);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The band of soot passing down the book between years (and as the book opens): where its lower
    /// edge is (0 the top of the screen, 1 the bottom), if it is passing. Above it the new year is cut,
    /// below it the old one still shows.
    fn band(&self) -> Option<f64> {
        let p = self.pass?;
        self.old.as_ref()?;
        let u = (self.t - p) / PASS;
        (0.0..1.0).contains(&u).then(|| -0.02 + (1.04 + BAND) * u)
    }

    fn mid(&self, i: usize) -> [f64; 2] {
        self.lay.subaks.get(i).map_or([0.0, 0.0], |l| {
            let p = scene::mid(l);
            [p[0] / self.ppp, p[1] / self.ppp]
        })
    }
}

/// The genggong's harmonic for subak `i`: lower the further down the canal.
fn harmonic(i: usize) -> f32 {
    [12.0, 10.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.5, 4.0, 3.0][i.min(9)]
}

fn pan_of(x: f64, w: f64) -> f32 {
    ((x / w.max(1.0)) * 2.0 - 1.0) as f32
}

impl Toy for Subak {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "subak leaves", SHADER, &sheet.view);
        let seed = 1;
        let mut year = Year::new(Kind::of(0, seed), seed);
        // it opens with the year under way: the top subak planted and flooding, the river running
        year.plant(0, false);
        for _ in 0..90 {
            year.step(1.0 / 60.0);
        }
        year.events.clear();
        let lay = Layout::new([size[0] as f64, size[1] as f64], ctx.ppp, year.fields.len());
        let opening = (!ctx.reduce_motion).then(|| (year.clone(), lay.clone(), 0));
        Ok(Subak {
            shown: year.clone(),
            year,
            level: 0,
            tally: 0,
            seed,
            on: [true; 3],
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            lay,
            drawn: None,
            drawing: 0,
            finger: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            sound: sound::Sound::default(),
            cracked: [0.0; sim::MAX],
            marks: Vec::with_capacity(sim::MAX * 2),
            rings: Vec::with_capacity(8),
            trail: Vec::with_capacity(64),
            // the book opens under a band of soot passing down it, the year already under way
            old: opening,
            pass: None,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "subak leaves", SHADER, &self.sheet.view);
        self.old = None;
        self.relayout();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x * self.ppp, e.y * self.ppp];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                // every touch is answered at once: rings cut where it came down, and a note
                if self.rings.len() >= 6 {
                    self.rings.remove(0);
                }
                self.rings.push((p, self.t));
                self.drawn = None;
                if self.finger.is_none() {
                    self.finger = Some((e.id, p));
                    self.trail.clear();
                    self.trail.push((p, self.t));
                    self.plant_at(ctx, p, true);
                }
            }
            Phase::Move => {
                if let Some((id, last)) = self.finger.filter(|f| f.0 == e.id) {
                    // every leaf the finger crosses, however fast it goes
                    let d = ((p[0] - last[0]).powi(2) + (p[1] - last[1]).powi(2)).sqrt();
                    let steps = (d / (8.0 * self.ppp)).ceil().clamp(1.0, 200.0) as usize;
                    for s in 1..=steps {
                        let u = s as f64 / steps as f64;
                        let q = [
                            last[0] + (p[0] - last[0]) * u,
                            last[1] + (p[1] - last[1]) * u,
                        ];
                        self.plant_at(ctx, q, false);
                    }
                    self.finger = Some((id, p));
                    if self.trail.len() >= 64 {
                        self.trail.remove(0);
                    }
                    self.trail.push((p, self.t));
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let mut left = dt.clamp(0.0, 0.5);
        while left > 1e-9 {
            let s = left.min(1.0 / 30.0);
            let pace = self.year.pace();
            self.year.step(s * pace);
            left -= s;
            self.hear();
            self.year.events.clear();
        }
        if self.year.over() {
            let gold = self.year.gold();
            if gold {
                self.level += 1;
                self.tally += 1;
            }
            // the old year stays below the band of soot until it passes down the book
            self.old = (!self.still).then(|| {
                (
                    self.year.clone(),
                    self.lay.clone(),
                    self.tally - u32::from(gold),
                )
            });
            self.pass = None;
            self.begin();
        }
        if self.old.is_some() && self.pass.is_none() {
            self.pass = Some(t);
        }
        if self.pass.is_some_and(|p| t - p >= PASS) {
            self.old = None;
            self.pass = None;
        }
        self.trail.retain(|q| t - q.1 < marks::TRAIL + 0.3);
        self.rings.retain(|q| t - q.1 < marks::RING);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.drawn.is_none() {
            self.drawing = d;
            self.shown.clone_from(&self.year);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let front = self.band();
        let wipe = if self.still {
            3.0
        } else {
            (self.drawing.rem_euclid(997)) as f32 * 0.61
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                wipe,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                0.0,
                if front.is_some() { BAND as f32 } else { 0.0 },
                (self.seed % 97) as f32 * 3.1,
                front.unwrap_or(-1.0) as f32,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let y = &self.year;
        let mut s = format!("{} {} {} {:.3}", self.level, self.tally, self.seed, y.t);
        for f in &y.fields {
            s += &format!(
                " {:.3} {:.4} {:.4} {:.4} {:.3}",
                f.planted.unwrap_or(-1.0),
                f.pests,
                f.harm,
                f.dry,
                f.wet
            );
        }
        Some(s)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() < 4 || v[0] < 0.0 || v[1] < 0.0 || v[2] < 0.0 {
            return;
        }
        let level = (v[0] as u32).min(1000);
        let seed = v[2] as u64;
        let mut y = Year::new(Kind::of(level, seed), seed);
        if v.len() != 4 + 5 * y.fields.len() {
            return;
        }
        y.on = self.on;
        y.t = v[3].clamp(0.0, sim::YEAR);
        for (i, f) in y.fields.iter_mut().enumerate() {
            let r = &v[4 + 5 * i..9 + 5 * i];
            f.planted = (r[0] >= 0.0).then(|| r[0].min(sim::LAST_PLANT).min(y.t));
            f.pests = r[1].clamp(0.0, 1.0);
            f.harm = r[2].clamp(0.0, 2.0);
            f.dry = r[3].clamp(0.0, 2.0);
            f.wet = r[4].clamp(0.0, 1.0);
        }
        // a year past its harvests is settled again by the next step
        y.done = None;
        self.level = level;
        self.tally = (v[1] as u32).min(level);
        self.seed = seed;
        self.year = y;
        self.shown.clone_from(&self.year);
        self.cracked = [0.0; sim::MAX];
        self.marks.clear();
        self.old = None;
        self.pass = None;
        self.relayout();
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = (0..self.year.fields.len())
            .map(|i| (format!("leaf{i}"), self.mid(i)))
            .collect();
        out.push(("top".into(), self.mid(0)));
        out.push((
            "bottom".into(),
            self.mid(self.year.fields.len().saturating_sub(1)),
        ));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let n = self.year.fields.len();
        let from = self.mid(1.min(n - 1));
        let to = self.mid(n - 1);
        Some(info::Demo::new(
            toy_words::DEMO,
            vec![info::Stroke::drag(0.5, 1.8, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&toy_words::RULES))
    }

    fn style(&self) -> Option<info::Style> {
        Some(toy_words::STYLE)
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        toy_words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sim::RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
            self.year.on = self.on;
        }
    }
}

toy_kit::ios_shell!(Subak);
