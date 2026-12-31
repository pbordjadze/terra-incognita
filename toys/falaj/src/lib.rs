//! Falaj (a working title): Falaj Daris at Nizwa, Oman, one of the aflaj UNESCO lists, its water shared
//! out by time. Each owner holds athars, half hours read from a sundial's shadow by day and from stars
//! rising over the ridge by night; the drinking water and the mosque's are taken first, highest, and below
//! them the gardens. A tap on a garden opens its gate (`sim.rs`): every garden must drink its share before
//! its palms brown, the go is won at sunset or dawn, lost when a garden dries, and the next begins by
//! itself, a little harder (`level.rs`).
//!
//! Painted as the 1315 copy of al-Jazari's Book of Knowledge of Ingenious Mechanical Devices was: reed-pen
//! ink and flat opaque watercolour on burnished paper, gold, everything drawn flat in elevation
//! (`brush.rs`, `page.rs`, `garden.rs`, `folio.wgsl`); and moved only as his water-driven automata move,
//! parts turning on pins and slabs lifting in slots, the water's waves stepping on with each drawing. The
//! sound is the water's own and his clocks' cymbal, whistle, pipe and drum (`sound.rs`).

pub mod brush;
pub mod garden;
pub mod leaf;
pub mod level;
pub mod owner;
pub mod page;
pub mod player;
pub mod sim;
pub mod sound;

use brush::{Brush, Lay};
use sim::{Event, Phase, Water};
use sound::{Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: Falaj Daris, by Nizwa (lon, lat).
pub const PLACE: (f64, f64) = (57.536, 22.9989);

/// Drawings a second: the automaton's steps.
const DRAWINGS: f64 = 10.0;
/// The highest level a go reaches.
const TOP_LEVEL: u32 = 9;

const FOLIO: &str = include_str!("folio.wgsl");

pub struct Falaj {
    water: Water,
    level: u32,
    seed: u64,
    sound: Sound,
    painter: Painter,
    sheet: Layer,
    folio: Backdrop,
    drawn: Option<i64>,
    drawing: i64,
    dirty: bool,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the go's clock when the last athar's line was crossed
    athar_at: f64,
    /// fingers down, so each touches once
    down: Vec<u64>,
    /// each touch's ring on the page, where (folio units) and when (the toy's clock)
    ripples: Vec<([f64; 2], f64)>,
}

/// How long a touch's ring spreads on the page (s).
const RIPPLE: f64 = 0.8;

impl Falaj {
    fn lay(&self) -> Lay {
        Lay::new([self.size[0] as f64, self.size[1] as f64], self.ppp)
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let lay = self.lay();
        let m = page::Moment {
            w: &self.water,
            drawing: if self.still { 0 } else { self.drawing },
            since_athar: self.water.t - self.athar_at,
            spine_to: self.spine_to(),
        };
        let mut b = Brush::new(&mut self.painter, lay, 1315);
        leaf::verso(&mut b);
        page::sky(&mut b, &m);
        page::ridge(&mut b, self.water.plan.night);
        page::village(&mut b, &m);
        garden::gold(&mut b, &self.water);
        page::sundial(&mut b, &m);
        page::wadi(&mut b, &m);
        garden::floor(&mut b, self.water.gardens.len());
        for i in 0..self.water.gardens.len() {
            garden::draw(
                &mut b,
                &self.water,
                i,
                m.drawing,
                m.spine_to,
                page::athar_pulse(&m),
            );
        }
        leaf::panels(&mut b);
        let won = match self.water.phase {
            Phase::Won(at) => Some(self.water.t - at),
            _ => None,
        };
        leaf::frame(&mut b, won);
        for &(p, at) in &self.ripples {
            let k = ((self.t - at) / RIPPLE).clamp(0.0, 1.0);
            let a = (1.0 - k) as f32;
            // the drop's wet mark on the paper, and its rings spreading
            b.dab(p, 9.0 - 3.0 * k, brush::ink::LAPIS, 0.35 * a);
            b.ring(p, 4.0 + 22.0 * k, 2.0, brush::ink::LAPIS, 0.9 * a);
            b.ring(p, 2.0 + 13.0 * k, 1.2, brush::ink::WHITE, 0.85 * a);
            b.glint(p, 16.0, 0.6 * a * a);
        }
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

    /// How far down the spine the water runs now (folio units).
    fn spine_to(&self) -> f64 {
        let w = &self.water;
        if w.wadi > 0.02 * w.flow() {
            return page::SPINE_END;
        }
        let n = w.gardens.len();
        w.gardens
            .iter()
            .filter(|g| g.front > 0.0)
            .map(|g| garden::branch(n, g).0[1] + 3.0)
            .fold(page::SPINE_TOP, f64::max)
    }

    /// A garden's gate on screen, in points.
    fn gate_pt(&self, i: usize) -> Option<[f64; 2]> {
        let g = self.water.gardens.get(i)?;
        // its slab, a little above the branch where it lifts
        let c = garden::gate(self.water.gardens.len(), g);
        let c = [c[0], c[1] - 4.0];
        let q = self.lay().px(c);
        Some([q[0] as f64 / self.ppp, q[1] as f64 / self.ppp])
    }

    /// The sounds and the clock for what the sim did this step.
    fn hear(&mut self) {
        let n = self.water.gardens.len();
        let pan = |w: &Water, i: usize| w.gardens.get(i).map_or(0.0, |g| g.side as f32 * 0.6);
        for k in 0..self.water.events.len() {
            let e = self.water.events[k];
            let p = pan(
                &self.water,
                match e {
                    Event::Opened(i)
                    | Event::Shut(i)
                    | Event::Given(i)
                    | Event::Refused(i)
                    | Event::Arrived(i)
                    | Event::Stone(i)
                    | Event::Gold(i)
                    | Event::Browning(i)
                    | Event::Lost(i) => i.min(n),
                    _ => n,
                },
            );
            let hit = match e {
                Event::Opened(_) => Hit::Gate { open: true, pan: p },
                Event::Shut(_) | Event::Given(_) => Hit::Gate {
                    open: false,
                    pan: p,
                },
                Event::Refused(_) => Hit::Rattle { pan: p },
                Event::Arrived(_) => Hit::Gulp { pan: p },
                Event::Stone(_) => Hit::Click {
                    pan: p,
                    gold: false,
                },
                Event::Gold(_) => Hit::Click { pan: p, gold: true },
                Event::Athar(_) => {
                    self.athar_at = self.water.t;
                    Hit::Clock
                }
                Event::Browning(_) => Hit::Rustle { pan: p },
                Event::Won => Hit::Won,
                Event::Lost(_) => Hit::Lost { pan: p },
                Event::Begin => {
                    self.athar_at = self.water.t;
                    Hit::Begin
                }
            };
            self.sound.hit(hit);
            self.dirty = true;
        }
        self.water.events.clear();
        let flows: Vec<(f32, f32)> = self
            .water
            .gardens
            .iter()
            .map(|g| (g.flow as f32, g.side as f32))
            .collect();
        let q = self.water.flow().max(0.1);
        self.sound.water(
            self.water.flow() as f32,
            (self.water.wadi / q) as f32,
            &flows,
        );
    }

    /// The next go: harder after a win, another of the same after a loss.
    fn next_go(&mut self) {
        if matches!(self.water.phase, Phase::Won(_)) {
            self.level = (self.level + 1).min(TOP_LEVEL);
        }
        self.seed = self.seed.wrapping_add(1);
        self.water.begin(level::plan(self.level, self.seed));
        self.dirty = true;
    }
}

impl Toy for Falaj {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.folio.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let folio = Backdrop::textured(&ctx.gpu, "falaj folio", FOLIO, &sheet.view);
        let mut water = Water::new(level::plan(0, 1));
        // it opens with the water already running into the first garden
        for _ in 0..30 {
            water.run(0.05);
        }
        Ok(Falaj {
            water,
            level: 0,
            seed: 1,
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            folio,
            drawn: None,
            drawing: 0,
            dirty: true,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            athar_at: 0.0,
            down: Vec::with_capacity(10),
            ripples: Vec::with_capacity(8),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.folio = Backdrop::textured(&ctx.gpu, "falaj folio", FOLIO, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
        self.dirty = true;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Touch::Down => {
                if self.down.contains(&e.id) || self.down.len() >= 10 {
                    return;
                }
                self.down.push(e.id);
                let p = self.lay().folio([e.x * self.ppp, e.y * self.ppp]);
                // every touch rings the page at once, like a drop on water
                if self.ripples.len() >= 8 {
                    self.ripples.remove(0);
                }
                self.ripples.push((p, self.t));
                self.dirty = true;
                if let Some(i) = garden::at(&self.water, p) {
                    self.water.tap(i);
                    ctx.haptic();
                    self.hear();
                } else {
                    let pan = ((p[0] - page::SPINE_X) / page::SPINE_X).clamp(-1.0, 1.0) as f32;
                    self.sound.hit(Hit::Drip { pan: pan * 0.6 });
                }
            }
            Touch::Move => {}
            Touch::Up | Touch::Cancel => self.down.retain(|&d| d != e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        if self.water.run(dt) {
            self.next_go();
        }
        self.hear();
        let t = self.t;
        self.ripples.retain(|&(_, at)| t - at < RIPPLE);
        if !self.ripples.is_empty() {
            self.dirty = true;
        }
        let rate = if self.still { DRAWINGS / 4.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing {
            self.drawing = d;
            self.dirty = true;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.dirty || self.drawn.is_none() {
            self.draw_sheet(ctx);
            self.drawn = Some(self.drawing);
            self.dirty = false;
        }
        let night = if self.water.plan.night { 1.0 } else { 0.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.ppp as f32,
                night,
                (self.t % 10_000.0) as f32,
                if self.still { 1.0 } else { 0.0 },
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.folio
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let w = &self.water;
        // (written as restore will read it back, so a save given back saves the same)
        let t = w.t.clamp(0.0, w.length() - 0.01);
        let mut s = format!("1 {} {} {} {}", self.level, self.seed, t, w.gold);
        for g in &w.gardens {
            s.push_str(&format!(
                " {} {} {} {} {}",
                g.wet,
                g.palms,
                g.spent,
                g.rented,
                u8::from(g.open)
            ));
        }
        s.push_str(" |");
        for &won in &w.tally {
            s.push(if won { 'w' } else { 'l' });
        }
        Some(s)
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let (nums, tally) = saved.split_once('|').unwrap_or((saved, ""));
        let v: Vec<f64> = nums
            .split_whitespace()
            .map(|s| s.parse::<f64>().unwrap_or(f64::NAN))
            .collect();
        if v.len() < 5 || v.iter().any(|x| !x.is_finite()) || v[0] != 1.0 {
            return;
        }
        let level = (v[1].clamp(0.0, TOP_LEVEL as f64)) as u32;
        let seed = v[2].clamp(0.0, 1e15) as u64;
        let plan = level::plan(level, seed);
        if v.len() != 5 + plan.gardens.len() * 5 {
            return;
        }
        self.level = level;
        self.seed = seed;
        self.water.begin(plan);
        self.water.events.clear();
        let w = &mut self.water;
        w.t = v[3].clamp(0.0, w.length() - 0.01);
        w.gold = v[4].clamp(0.0, w.plan.gold);
        for (i, g) in w.gardens.iter_mut().enumerate() {
            let k = 5 + i * 5;
            g.wet = v[k].clamp(0.0, 1.0);
            g.palms = v[k + 1].clamp(0.0, 1.0);
            g.spent = v[k + 2].clamp(0.0, g.share);
            g.rented = v[k + 3].clamp(0.0, w.plan.gold);
            g.open = v[k + 4] > 0.5;
            g.front = if g.open { 1.0 } else { 0.0 };
        }
        w.tally = tally
            .chars()
            .filter_map(|c| match c {
                'w' => Some(true),
                'l' => Some(false),
                _ => None,
            })
            .take(24)
            .collect();
        self.athar_at = w.t;
        self.dirty = true;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        (0..self.water.gardens.len())
            .filter_map(|i| self.gate_pt(i).map(|p| (format!("garden-{i}"), p)))
            .collect()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // the ghost finger opens the garden that will dry next, then shuts it
        let w = &self.water;
        let next = (0..w.gardens.len())
            .filter(|&i| !w.gardens[i].open)
            .min_by(|&a, &b| w.gardens[a].wet.total_cmp(&w.gardens[b].wet))
            .unwrap_or(0);
        let at = self.gate_pt(next)?;
        Some(info::Demo::new(
            "Gardens share one channel. Tap one to open its gate.",
            vec![info::Stroke::tap(0.5, at), info::Stroke::tap(2.6, at)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Falaj Daris shares water by time. Each white stone is an athar, half an hour with its gate open.",
            "Keep every garden green till sunset; at night, till dawn.",
            "The rules are above: what if you switch a rule off?",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Book of Knowledge of Ingenious Mechanical Devices",
            maker: "al-Jazari, copied by Farrukh ibn ʿAbd al-Latif",
            place: "Syria or Iraq",
            year: 1315,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&sim::RULES, &self.water.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.water.on.get_mut(i) {
            *o = on;
            self.dirty = true;
        }
    }
}

/// The museum's wall labels (every link fetched first: SOURCES.md).
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "The Elephant Clock",
            "al-Jazari's book, copied by Farrukh ibn ʿAbd al-Latif, 1315",
            "Ink, opaque watercolour and gold on paper. Every half hour a figure strikes a cymbal and a bird whistles.",
        ).at(36.29, 33.51)
        .see(
            "See the folio at the Met",
            "https://www.metmuseum.org/art/collection/search/451402",
        ),
        Exhibit::sound(
            "The elephant clock's half hour",
            "al-Jazari, Diyarbakır, 1206",
            "A bowl sinks in water for half an hour, drops a ball, and a cymbal and a whistle sound. Here a cymbal strikes each athar.",
        ).at(40.23, 37.91)
        .see("Read about it", "https://en.wikipedia.org/wiki/Elephant_clock"),
        Exhibit::real(
            "Water Institutional Arrangements of Falaj Al Daris",
            "Ahmed Salim Al-Marshoudi, 2018",
            "The falaj's keepers told him: an athar is half an hour of a 3 m stick's shadow, 48 to a day, shared over eight days.",
        ).here()
        .see(
            "Read the paper",
            "https://nepjol.info/index.php/IJSSM/article/view/19006/15568",
        ),
        Exhibit::place(
            "Falaj Daris, Nizwa, Oman",
            "One of the five aflaj UNESCO listed in 2006",
            "It runs through Nizwa's gardens to this day. Some villages still keep a sundial to time the shares.",
        )
        .see(
            "Read about the aflaj",
            "https://en.wikipedia.org/wiki/Aflaj_Irrigation_Systems_of_Oman",
        ),
    ]
}

toy_kit::ios_shell!(Falaj);
