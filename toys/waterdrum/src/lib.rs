//! Water Music (a working title): the women's water music of Gaua, in the Banks Islands of Vanuatu. Four
//! women stand waist deep in a pool and drum on its surface, each with her own stroke (a plunge, a flat
//! slap, a cupped slap, a handful scooped and thrown) on her own pulses, so the four parts interlock into
//! one rhythm, the leader calling a phrase and the others answering (`song.rs`, `band.rs`). Left alone they
//! play on. A touch takes the woman whose side it falls on: the leader counts in, and a piece of eight bars
//! is played with that finger playing her part, the others played by their women; strike her pulses (the
//! flowers close in to her hands on each) and the piece holds, three in a row each faster. Up to four play.
//!
//! The water's sound is modelled from how a hand makes it: the pocket of air, its pinched-off bubble at
//! its Minnaert frequency, the spray coming down (`water.rs`), with the women's voices (`chant.rs`), on a
//! portable tape of 1959 (`sound.rs`).
//!
//! It is drawn as John and Faith Hubley made Moonbird (New York, 1959): drawings in wax crayon under a wash
//! of ink, which the wax resists, and the figures on sheets of their own painted black all round, shot over
//! the background as a second exposure (`crayon.rs`, `surface.rs`, `women.rs`, `camera.wgsl`).

pub mod band;
pub mod chant;
pub mod crayon;
pub mod pool;
pub mod song;
pub mod sound;
pub mod surface;
pub mod water;
pub mod women;

use band::{Band, Fell, Plan, Planned};
use crayon::{Crayon, Rng, Sheet};
use pool::Pool;
use song::PART;
use sound::{Msg, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: Gaua, Banks Islands, Vanuatu (lon, lat).
pub const PLACE: (f64, f64) = (167.52, -14.27);

/// Drawings a second (on twos: each photographed for two frames of 24), and a new one at every stroke.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The sheets are drawn at half the screen's pixels (crayon on paper is soft; the tooth is the camera's).
const SHEET: f64 = 0.5;
/// Blank layer between the two sheets (px), so a mark running off one never lands on the other.
const GAP: u32 = 128;

const CAMERA: &str = include_str!("camera.wgsl");

/// A finger down: its seat, where it came down and was last, and whether it has ploughed off.
#[derive(Clone, Copy)]
struct Finger {
    id: u64,
    seat: usize,
    from: [f64; 2],
    last: [f64; 2],
    t: f64,
    ploughing: bool,
}

pub struct Waterdrum {
    band: Band,
    pool: Pool,
    sound: Sound,
    painter: Painter,
    sheets: Layer,
    sheet_size: [u32; 2],
    camera: Backdrop,
    /// strokes planned, waiting for their moment to show
    coming: Vec<Planned>,
    taken: Vec<Planned>,
    fingers: Vec<Finger>,
    /// the rule "air under the hand"
    air: bool,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    drawing: i64,
    drawn: Option<i64>,
    strokes: u64,
    seen_strokes: u64,
    /// the drawing's moment, kept for the frame: the pool as it was, the cues, the hands
    shown: Pool,
    cues: surface::Cues,
    lifts: [(f64, f64); 4],
    shadows: Vec<([f64; 2], f64)>,
    shown_t: f64,
    dirty: bool,
    slot: i64,
    keys: i64,
}

fn sheet_size(w: u32, h: u32) -> [u32; 2] {
    let sw = ((w as f64 * SHEET).ceil() as u32).max(1);
    let sh = ((h as f64 * SHEET).ceil() as u32).max(1);
    [sw, sh * 2 + GAP]
}

impl Waterdrum {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    /// A stroke shows (and, for the band's, already sounds at its sample).
    fn show(&mut self, seat: usize, kind: song::Kind, t: f64, air: bool, big: bool, vel: f64) {
        self.pool.strike(seat, kind, t, air && self.air, big, vel);
        self.strokes += 1;
    }

    /// The drawing's moment: the pool, the cues and the hands as they are now.
    fn snapshot(&mut self) {
        let t = self.t;
        self.shown.splashes.clone_from(&self.pool.splashes);
        self.shown.wake.clone_from(&self.pool.wake);
        self.shown.hands = self.pool.hands;
        self.cues.take(&self.band);
        for s in 0..4 {
            self.lifts[s] = self.pool.lift(s, t, self.band.next_strike(s, t));
        }
        self.shown_t = t;
        self.dirty = true;
    }

    fn draw_sheets(&mut self, ctx: &mut Ctx) {
        let t = self.shown_t;
        let k = self.ppp * SHEET;
        let seed = if self.still { 3 } else { self.drawing as u64 };
        let women_y = ((self.sheet_size[1] - GAP) / 2 + GAP) as f64;
        let lifts = self.lifts;
        self.shadows.clear();
        for (s, l) in lifts.iter().enumerate() {
            let (h, _) = women::hands(&self.shown, s, l.0, l.1);
            self.shadows.extend(h.iter().map(|&p| (p, l.0)));
        }
        let mut c = Crayon {
            painter: &mut self.painter,
            k,
            women_y,
            rng: Rng::new(seed),
            sheet: Sheet::Water,
            wobble: if self.still { 0.0 } else { 0.45 },
        };
        surface::draw(&mut c, &self.shown, &self.cues, t, &self.shadows);
        c.sheet = Sheet::Women;
        // the figures drawn by hand too, each drawing a little differently: the same wobbling wax line
        c.wobble = if self.still { 0.0 } else { 0.8 };
        for (s, &(z, throw)) in lifts.iter().enumerate() {
            women::woman(&mut c, &self.shown, s, z, throw, PART[s]);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheets.view,
            self.sheet_size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn plan_out(&mut self) {
        self.band.take(&mut self.taken);
        let air = self.air_of(true);
        for p in self.taken.drain(..) {
            let msg = match p.what {
                Plan::Stroke {
                    seat,
                    kind,
                    vel,
                    finale,
                    dead,
                } => sound::stroke(kind, vel, if dead { 0.0 } else { air }, finale, seat),
                Plan::Note { note, group, secs } => Msg::Note {
                    semis: note.semis,
                    vowel: note.vowel,
                    secs,
                    group,
                },
                Plan::Call(k) => Msg::Call(k),
            };
            self.sound.at(p.t, msg);
            if matches!(p.what, Plan::Stroke { .. }) && self.coming.len() < 64 {
                self.coming.push(p);
            }
        }
    }

    /// How much air a hand holds: all of it on her pulse, some off it, none with the rule switched off.
    fn air_of(&self, on_pulse: bool) -> f32 {
        match (self.air, on_pulse) {
            (false, _) => 0.06,
            (true, true) => 1.0,
            (true, false) => 0.4,
        }
    }

    fn release(&mut self, id: u64) {
        self.fingers.retain(|f| f.id != id);
        if !self.fingers.iter().any(|f| f.ploughing) {
            self.sound.now(Msg::Plough(0.0));
        }
    }
}

impl Toy for Waterdrum {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ss = sheet_size(size[0], size[1]);
        let sheets = Layer::new(&ctx.gpu, ss);
        let camera = Backdrop::textured(&ctx.gpu, "waterdrum camera", CAMERA, &sheets.view);
        let ppp = toy_kit_ppp(ctx.ppp);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        Ok(Waterdrum {
            band: Band::new(),
            pool: Pool::new(pts),
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheets,
            sheet_size: ss,
            camera,
            coming: Vec::with_capacity(64),
            taken: Vec::with_capacity(64),
            fingers: Vec::with_capacity(8),
            air: true,
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
            drawing: 0,
            drawn: None,
            strokes: 0,
            seen_strokes: 0,
            shown: Pool::new(pts),
            cues: surface::Cues::default(),
            lifts: [(0.0, 0.0); 4],
            shadows: Vec::with_capacity(8),
            shown_t: 0.0,
            dirty: false,
            slot: i64::MIN,
            keys: 0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = toy_kit_ppp(ctx.ppp);
        self.sheet_size = sheet_size(self.size[0], self.size[1]);
        self.sheets = Layer::new(&ctx.gpu, self.sheet_size);
        self.camera = Backdrop::textured(&ctx.gpu, "waterdrum camera", CAMERA, &self.sheets.view);
        let pts = self.points();
        self.pool.resize(pts);
        self.shown = Pool::new(pts);
        self.fingers.clear();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        let seat = self.pool.seats.finger(&e);
        match e.phase {
            Phase::Down => {
                let Some(s) = seat else { return };
                if self.fingers.len() >= 10 {
                    return;
                }
                let fell = self.band.touch(s, e.t);
                let air = !matches!(fell, Fell::Stray);
                let kind = PART[s];
                let vel = if matches!(fell, Fell::Hit { .. }) {
                    1.0
                } else {
                    0.85
                };
                self.sound
                    .now(sound::stroke(kind, vel as f32, self.air_of(air), false, s));
                let at = e.t.min(self.t + 0.1).max(self.t - 0.5);
                self.show(s, kind, at, air, false, vel);
                ctx.feel(if kind == song::Kind::Plunge {
                    Haptic::Thud
                } else {
                    Haptic::Firm
                });
                self.fingers.push(Finger {
                    id: e.id,
                    seat: s,
                    from: p,
                    last: p,
                    t: e.t,
                    ploughing: false,
                });
            }
            Phase::Move => {
                let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
                    return;
                };
                let moved = (p[0] - f.from[0]).hypot(p[1] - f.from[1]);
                if moved > 14.0 {
                    f.ploughing = true;
                }
                if f.ploughing && p[0].is_finite() && p[1].is_finite() {
                    let dt = (e.t - f.t).max(1.0 / 240.0);
                    let speed = (p[0] - f.last[0]).hypot(p[1] - f.last[1]) / dt;
                    self.sound
                        .now(Msg::Plough((speed / 600.0).clamp(0.0, 1.0) as f32));
                    self.pool.plough(p, self.t);
                    self.strokes += 1;
                }
                f.last = p;
                f.t = e.t;
                let _ = f.seat;
            }
            Phase::Up | Phase::Cancel => self.release(e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        self.sound.clock(t);
        self.band.update(t);
        self.plan_out();
        // the band's strokes show as their moment comes
        let mut i = 0;
        while i < self.coming.len() {
            let p = self.coming[i];
            if p.t <= t + 0.5 / FRAMES {
                self.coming.swap_remove(i);
                if let Plan::Stroke {
                    seat,
                    kind,
                    vel,
                    finale,
                    dead,
                } = p.what
                {
                    self.show(seat, kind, p.t, !dead, finale, vel as f64);
                }
            } else if p.t > t + 5.0 {
                self.coming.swap_remove(i);
            } else {
                i += 1;
            }
        }
        self.pool.update(t);
        // a new drawing on twos, and at once for a stroke (the animator's key), counted here so the drawing
        // shown never hangs on how often the frame is drawn
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let slot = (t * rate).floor().clamp(-1e12, 1e12) as i64;
        if slot != self.slot {
            self.slot = slot;
            self.keys = 0;
        }
        if self.strokes != self.seen_strokes {
            self.seen_strokes = self.strokes;
            self.keys = (self.keys + 1).min(15);
        }
        self.drawing = slot * 16 + self.keys;
        // each drawing is of the state as it changes, kept for the frame to draw: what a frame shows never
        // hangs on when it is drawn
        if self.drawn != Some(self.drawing) {
            self.snapshot();
            self.drawn = Some(self.drawing);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.dirty {
            self.draw_sheets(ctx);
            self.dirty = false;
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = Rng::new(e as u64 ^ 0xFEED);
        let ppp = self.ppp;
        let weave = |r: &mut Rng| [r.signed() * 0.9 * ppp * k, r.signed() * 0.7 * ppp * k];
        let wa = weave(&mut r);
        let wb = weave(&mut r);
        let half = ((self.sheet_size[1] - GAP) / 2) as f32 / self.sheet_size[1] as f32;
        let params = BackdropParams {
            time: self.t as f32,
            scale: half,
            center: [0.0, 0.0],
            p: [
                wa[0] as f32,
                wa[1] as f32,
                wb[0] as f32,
                wb[1] as f32,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(9973)) as f32,
                ppp as f32,
                if self.still { 1.0 } else { 0.0 },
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
        Some(self.band.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.band.restore(saved);
    }

    fn paused(&mut self) {
        self.fingers.clear();
        self.pool.seats.lift_all();
        self.sound.now(Msg::Plough(0.0));
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = ["bottom", "right", "top", "left"]
            .iter()
            .enumerate()
            .map(|(s, n)| (n.to_string(), self.pool.spot(s)))
            .collect();
        let p = self.points();
        out.push(("middle".into(), [p[0] * 0.5, p[1] * 0.5]));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.pool.spot(0);
        // the first tap starts a piece: the count-in, then her pulses 0, 3 and 6 of each bar
        let (bpm, ..) = band::level(0);
        let pulse = 30.0 / bpm;
        let first = 0.4 + 0.35 + 8.0 * pulse;
        let mut taps = vec![info::Stroke::tap(0.4, at)];
        for bar in 0..2 {
            for p in [0.0, 3.0, 6.0] {
                taps.push(info::Stroke::tap(
                    first + (bar as f64 * 8.0 + p) * pulse,
                    at,
                ));
            }
        }
        Some(info::Demo::new(
            "Water music at Gaua. Tap as the flowers close on her hands.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On Gaua, in Vanuatu, women stand waist deep and drum on the water: slaps, cupped slaps, plunges, handfuls thrown.",
            "Which of them keeps the rhythm? None alone. Each plays her own stroke on her own beats, and the parts fit into one.",
            "Tap the water near a woman to take her part, then tap each time the flowers close on her hands. Up to four can play. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Moonbird",
            maker: "John and Faith Hubley",
            place: "New York",
            year: 1959,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(
            &["Air under the hand", "Each her own part"],
            &[self.air, self.band.interlock],
        )
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.air = on,
            1 => self.band.interlock = on,
            _ => {}
        }
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }
}

fn toy_kit_ppp(p: f64) -> f64 {
    if p.is_finite() && p > 0.0 {
        p.clamp(0.5, 8.0)
    } else {
        1.0
    }
}

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Moonbird",
            "John and Faith Hubley, New York, 1959",
            "Drawn in wax crayon with ink washed over it, the figures on blacked-out sheets shot over the backgrounds as a second exposure.",
        ).at(-73.99, 40.73)
        .see(
            "Read about it",
            "https://animationobsessive.substack.com/p/when-indie-animation-won-its-first",
        ),
        Exhibit::sound(
            "Moonbird's soundtrack",
            "The Hubleys' sons, recorded in one afternoon, 1959",
            "Real play taped first and the film drawn to it. Here the women and the water as if taped at the pool.",
        ).at(-73.99, 40.73)
        .see(
            "Read about it",
            "https://www.skwigly.co.uk/100-greatest-animated-shorts-moonbird-john-faith-hubley/",
        ),
        Exhibit::real(
            "The sounds of the water music of Vanuatu",
            "Randy Hurd and John Allen, Acoustical Society of America, 2025",
            "Filmed fast in a tank: a flat slap traps a wide shallow pocket of air, a plunge a deep one. The larger the cavity, the deeper the sound.",
        ).at(-111.94, 41.19)
        .see(
            "Read the summary",
            "https://acoustics.org/the-sounds-of-the-water-music-of-vanuatu/",
        ),
        Exhibit::place(
            "Leweton Cultural Village, Espiritu Santo",
            "The Mwerlap-speaking people of Gaua and Merelava",
            "Women from Gaua and Merelava play their water music, Etëtung, for visitors at Leweton, near Luganville.",
        )
        .see(
            "Read about it",
            "https://www.vanuatu.travel/nz/leweton-cultural-experience",
        ),
    ]
}

toy_kit::ios_shell!(Waterdrum);
