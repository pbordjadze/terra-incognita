//! Kecak (a working title): the kecak at Uluwatu, Bali, at dusk. A circle of men round a lamp chant "cak"
//! in three interlocking parts, each on its own counts, so together the calls never stop (`chant.rs`).
//! A party game for three or more round one phone or iPad: the circle is cut into six arcs, and whoever
//! taps an arc keeps its part, tapping on its counts. Parts kept true together grow the fire; a part
//! dropped goes quiet and thins it; alone, the rest of the circle chants every part for you. A passage
//! lasts a minute, quickening; if the fire reaches the top the leader cries and the circle stops at once
//! (`game.rs`), the men lie back, and a small flame is painted on the card's margin.
//!
//! It is painted as Joseph Plateau's phenakistiscope was (Ghent and Brussels, 1832–33): pictures in ink
//! and transparent watercolour round a card disc with slits at its rim, spun before a mirror and seen in
//! the mirror through the slits. Here each picture is painted anew from the chant (`hand.rs`, `men.rs`,
//! `disc.rs`), two to each pulse, and the mirror's view shows it (`mirror.wgsl`). The sound is a chorus of
//! bellows-and-reed speaking machines, as Kempelen built and Wheatstone rebuilt them (`sound.rs`).

pub mod chant;
pub mod disc;
pub mod game;
pub mod hand;
pub mod men;
pub mod sound;

use chant::{Call, Chant, Keeper};
use game::{Match, Phase, Seats, SEATS};
use hand::Hand;
use std::f64::consts::TAU;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: the kecak's stage on the cliff beside Pura Luhur Uluwatu, Bali (lon, lat).
pub const PLACE: (f64, f64) = (115.0849, -8.8291);

const MIRROR: &str = include_str!("mirror.wgsl");
/// Pictures a pulse (two looks through the slits for each count).
const PICTURES: f64 = 2.0;
/// Pictures a second while the circle lies back.
const RESTING: f64 = 10.0;

pub struct Kecak {
    seats: Seats,
    game: Match,
    chant: Chant,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    mirror: Backdrop,
    /// the picture on the sheet now, the picture due, and the clock that counts them
    drawn: Option<u64>,
    picture: u64,
    clock: f64,
    state: disc::State,
    /// the passage's start this chant was restarted for
    began: f64,
    tally: usize,
    sway: f64,
    /// the end of a passage's moments: the cut-off said
    cut: bool,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Kecak {
    fn ends(&self) -> (f64, f64) {
        let k = self.t - self.game.since;
        match self.game.phase {
            Phase::Playing => (0.0, 0.0),
            Phase::Won { .. } => {
                let back = ((k - 2.0) / 0.5).clamp(0.0, 1.0);
                (1.0 - back, back * back * (3.0 - 2.0 * back))
            }
            Phase::Ready => {
                let up = ((k - (game::REST - 0.8)) / 0.8).clamp(0.0, 1.0);
                (0.0, 1.0 - up * up * (3.0 - 2.0 * up))
            }
        }
    }

    fn snapshot(&mut self) {
        let (all_up, back) = self.ends();
        let mut s = disc::State {
            fire: self.shown_fire(),
            sway: self.sway,
            all_up,
            back,
            tally: self.tally,
            picture: self.picture,
            ..Default::default()
        };
        for (i, p) in self.chant.parts.iter().enumerate() {
            s.lift[i] = p.lift;
            s.kept[i] = p.true_;
            s.person[i] = matches!(p.keeper, Keeper::Person { .. });
            s.answer[i] = p.answer;
            s.quiet[i] = matches!(p.keeper, Keeper::Dropped { .. });
        }
        self.state = s;
    }

    /// The fire as painted: at the end of a passage that reached the top it flares, and it sinks while
    /// the circle lies back.
    fn shown_fire(&self) -> f64 {
        let k = self.t - self.game.since;
        match self.game.phase {
            Phase::Won { top: true } => 1.0,
            Phase::Won { top: false } => self.chant.fire,
            Phase::Ready => self.chant.fire * (0.55 + 0.45 * (-k).exp()),
            Phase::Playing => self.chant.fire,
        }
    }

    fn paint(&mut self, ctx: &mut Ctx) {
        let seed = if self.still { 7 } else { self.picture };
        let (c, r) = (self.seats.centre, self.seats.radius);
        let mut h = Hand::new(&mut self.painter, c, r, self.ppp, seed);
        disc::paint(&mut h, &self.state);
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

    /// The chant's calls, heard.
    fn voice(&mut self) {
        let fire = self.chant.fire;
        for c in self.chant.calls.drain(..) {
            let hit = match c {
                Call::Cak {
                    seat,
                    strength,
                    person,
                } => sound::Hit::Cak {
                    pan: pan_of(seat),
                    strength: strength as f32 * if person { 1.0 } else { 0.7 },
                    men: if person {
                        3 + (fire * 5.0) as u8
                    } else {
                        2 + (fire * 3.0) as u8
                    },
                    clash: false,
                },
                Call::Clash { seat } => sound::Hit::Cak {
                    pan: pan_of(seat),
                    strength: 0.6,
                    men: 2,
                    clash: true,
                },
                Call::Pung { down } => sound::Hit::Pung { down },
                Call::Gap { .. } => continue,
            };
            self.sound.hit(hit);
        }
    }

    /// The end of a passage: every arm up and the calls rolling round the whole circle, then the cut.
    fn ending(&mut self, ctx: &mut Ctx, dt: f64) {
        let k = self.t - self.game.since;
        if k < 2.0 {
            // the whole circle on every pulse, twice as fast
            let rate = 2.0 * chant::RATE[1];
            let (a, b) = (((k - dt) * rate).floor(), (k * rate).floor());
            if b > a {
                let seat = (b as usize * 5) % SEATS;
                self.sound.hit(sound::Hit::Cak {
                    pan: pan_of(seat),
                    strength: 0.85,
                    men: 6,
                    clash: false,
                });
            }
        } else if !self.cut {
            self.cut = true;
            self.sound.hit(sound::Hit::Cut);
            ctx.feel(toy_kit::chrome::Haptic::Thud);
        }
    }

    fn pulse_rate(&self) -> f64 {
        if self.game.playing() {
            Chant::rate(self.game.elapsed(self.t))
        } else {
            chant::RATE[1]
        }
    }

    /// Where a seat's arc is, in points (for the plans and the demo).
    fn seat_pt(&self, i: usize) -> [f64; 2] {
        let p = disc::seat_point(&self.seats, i);
        [p[0] / self.ppp, p[1] / self.ppp]
    }
}

/// Where an arc sits left to right, for the sound.
fn pan_of(seat: usize) -> f32 {
    (Seats::angle(seat).cos() * 0.85) as f32
}

impl Toy for Kecak {
    // (the mirror's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.mirror.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let mirror = Backdrop::textured(&ctx.gpu, "kecak mirror", MIRROR, &sheet.view);
        let seats = Seats::facing([size[0] as f64, size[1] as f64]);
        // it opens mid-passage: the circle already chanting, the fire burning low
        let game = Match::new(0.0, 12.0);
        let mut chant = Chant::new();
        chant.pos = 12.0 * Chant::rate(6.0);
        chant.calls.clear();
        Ok(Kecak {
            seats,
            began: game.began,
            game,
            chant,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            mirror,
            drawn: None,
            picture: 0,
            clock: 0.0,
            state: disc::State::default(),
            tally: 0,
            sway: 0.0,
            cut: false,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.seats
            .resize([self.size[0] as f64, self.size[1] as f64]);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.mirror = Backdrop::textured(&ctx.gpu, "kecak mirror", MIRROR, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x * self.ppp, e.y * self.ppp];
        let Some(seat) = self.seats.finger(&e, p) else {
            return;
        };
        if e.phase != Touch::Down || !e.t.is_finite() {
            return;
        }
        let t = e.t.max(self.t);
        if self.game.touch(t) {
            // a new passage, from this touch: its first pulse is now
            self.chant.restart();
            // (pulse 0 falls on the touch itself, between two frames)
            self.chant.pos = -(t - self.t) * chant::RATE[0];
            self.began = self.game.began;
            self.cut = false;
        }
        if self.game.playing() {
            let rate = self.pulse_rate();
            self.chant.tap(seat, t - self.t, rate);
            self.voice();
            ctx.haptic();
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = t;
        self.game.update(t);
        if self.game.began != self.began {
            // a passage started by itself after the rest
            self.began = self.game.began;
            self.chant.restart();
            self.cut = false;
        }
        for ev in self.game.take_events() {
            match ev {
                game::Event::Won { top } => {
                    self.sound.hit(sound::Hit::Cry { top });
                    if top {
                        self.tally = (self.tally + 1).min(disc::TALLY);
                    }
                }
                game::Event::Started => {}
            }
        }
        let into = self.game.elapsed(t);
        let playing = self.game.playing();
        self.chant.run(dt, into, playing);
        for c in &self.chant.calls {
            if let Call::Cak {
                seat, person: true, ..
            } = *c
            {
                self.game.point(seat);
            }
        }
        if playing && self.chant.topped {
            self.game.won(t, true);
        }
        if let Phase::Won { .. } = self.game.phase {
            self.ending(ctx, dt);
        }
        // (KECAK_LOG=1 prints the chant each second: how tools/toys/kecak/plans.py's TOP is found)
        if std::env::var_os("KECAK_LOG").is_some() && (t - dt).floor() != t.floor() {
            eprintln!(
                "t {t:.1} fire {:.2} people {} phase {:?} pos {:.1}",
                self.chant.fire,
                self.chant.people(),
                self.game.phase,
                self.chant.pos
            );
        }
        self.voice();
        self.sound
            .set(self.shown_fire(), matches!(self.game.phase, Phase::Playing));
        // the circle sways once every two cycles
        let rate = self.pulse_rate();
        self.sway = (self.sway + dt * rate / 16.0 * TAU) % TAU;
        let pictures = if playing { PICTURES * rate } else { RESTING };
        let pictures = if self.still { pictures * 0.5 } else { pictures };
        self.clock += dt * pictures;
        if self.clock >= 1.0 || self.picture == 0 {
            self.clock = self.clock.fract().clamp(0.0, 1.0);
            self.picture = self.picture.wrapping_add(1);
            self.snapshot();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.picture) {
            self.paint(ctx);
            self.drawn = Some(self.picture);
        }
        let turn = (self.picture % disc::SLITS as u64) as f64 * TAU / disc::SLITS as f64;
        let mut r = hand::Rng::new(self.picture ^ 0x5117);
        let look = if self.still {
            1.0
        } else {
            1.0 + 0.012 * r.signed()
        };
        let params = BackdropParams {
            time: (self.t % 1000.0) as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.seats.centre[0] as f32,
                self.seats.centre[1] as f32,
                self.seats.radius as f32,
                (self.picture % 100_000) as f32,
                if self.still { 0.0 } else { turn as f32 },
                look as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.mirror
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.chant.fire, self.tally))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 2 {
            self.chant.fire = v[0].clamp(0.0, chant::CHORUS_FIRE + 0.1);
            self.tally = (v[1].max(0.0) as usize).min(disc::TALLY);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = (0..SEATS)
            .map(|i| (format!("seat{i}"), self.seat_pt(i)))
            .collect();
        let c = self.seats.centre;
        out.push(("fire".into(), [c[0] / self.ppp, c[1] / self.ppp]));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(DEMO, demo_taps(self)))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&RULES_TEXT))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the phenakistiscope",
            maker: "Joseph Plateau",
            place: "Ghent",
            year: 1833,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&chant::RULES, &self.chant.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.chant.on.get_mut(i) {
            *o = on;
        }
    }
}

const DEMO: &str = "The kecak at Uluwatu. Tap your arc on its counts.";

const RULES_TEXT: [&str; 4] = [
    "The kecak at Uluwatu, in Bali: a circle of men round a lamp, chanting cak.",
    "Who keeps the sound going? No one part. Three parts call on different counts, each filling the others' gaps.",
    "The rules are above.",
    "Each of you taps the arc nearest you, on its counts. Keep together and the fire climbs.",
];

/// The demo's ghost fingers: three neighbouring arcs, each tapping its own counts for a few seconds,
/// timed from the pulse as it will be when the demo plays (a fresh passage starts at the first tap).
fn demo_taps(k: &Kecak) -> Vec<info::Stroke> {
    let fresh = !k.game.joined || !k.game.playing();
    let (pos0, into0) = if fresh {
        (0.0, 0.0)
    } else {
        (k.chant.pos, k.game.elapsed(k.t))
    };
    let start = 0.5;
    let mut taps = Vec::new();
    for seat in [0usize, 1, 5] {
        let at = k.seat_pt(seat);
        // walk the pulses forward from the first tap
        let (mut pos, mut into, mut t) = (pos0, into0, start);
        let mut n = pos.ceil() as i64;
        while t < start + 4.5 && taps.len() < 40 {
            let rate = Chant::rate(into);
            let wait = (n as f64 - pos) / rate;
            t += wait;
            into += wait;
            pos = n as f64;
            if k.chant.calls_on(seat, n) && t <= start + 4.5 {
                taps.push(info::Stroke::tap(t, at));
            }
            n += 1;
        }
    }
    taps.sort_by(|a, b| a.start.total_cmp(&b.start));
    taps
}

fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The phenakistiscope",
            "Joseph Plateau, Ghent, 1832–33",
            "Pictures painted round a card disc with slits at its rim. Spin it before a mirror, look through the slits, and they move.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Phenakistiscope"),
        Exhibit::sound(
            "The speaking machine",
            "Wolfgang von Kempelen, 1791; rebuilt by Charles Wheatstone, 1837",
            "Bellows for lungs, one reed for a voice, a rubber mouth shaped by hand. It could not say k, so cak comes out as chap.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/Wolfgang_von_Kempelen%27s_speaking_machine",
        ),
        Exhibit::real(
            "Kecak: The Music",
            "Kendra Stepputat, Kecak and Cultural Tourism on Bali",
            "Thirty to 150 singers, the pengecak. Their interlocking cak calls are the base of the whole performance.",
        )
        .see(
            "Read the chapter",
            "https://www.cambridge.org/core/books/kecak-and-cultural-tourism-on-bali/kecak-the-music/EDEE184D225FBCCCEAA4FF44A724B858",
        ),
        Exhibit::place(
            "Uluwatu, Bali, Indonesia",
            "The open-air stage beside the temple on the cliff",
            "Danced every day at six in the evening on the cliff's edge, 70 metres over the sea, with the sunset behind.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Uluwatu_Temple"),
    ]
}

toy_kit::ios_shell!(Kecak);
