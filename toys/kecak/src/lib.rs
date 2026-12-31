//! Kecak (a working title): the kecak at Uluwatu, Bali, at dusk. A circle of men round a lamp chant "cak"
//! in three interlocking parts, each on its own counts, so together the calls never stop (`chant.rs`).
//! A party game for three or more round one phone or iPad: the circle is cut into six arcs, one at each
//! seat round the screen's edges (`game.rs`, on the kit's seats and rounds), each on its own piece of
//! coloured plastic once someone sits there (pencilled till then) with its three counts on it. Whoever taps in a seat keeps its part, tapping as
//! the ring slides onto their counts; parts kept true together grow the fire; a part dropped goes quiet,
//! left in pencil; alone, the rest of the circle chants every part for you. A passage lasts forty seconds at
//! most, quickening; if the fire reaches the top the leader cries and the circle stops at once, the men
//! lie back, and one of the table's three lamps round the fire is lit. Three in a row is the match.
//!
//! It is drawn as Dwi Koendoro and I Santosa made their first animation (Jakarta, 1974): pen and ink on
//! kertas buram over a light box made from an old dish rack, a kerosene lamp under it, a little plastic
//! tablecloth instead of cels, shot on 8 mm (`hand.rs`, `men.rs`, `sheet.rs`, `lightbox.wgsl`). The sound
//! is the chorus as the kecak was first carried away from Bali: on a battery tape recorder in the field,
//! two small microphones in the circle (`sound.rs`, `tape.rs`).

pub mod chant;
pub mod game;
pub mod hand;
pub mod men;
pub mod sheet;
pub mod sound;
pub mod tape;

use chant::{Call, Chant, Keeper};
use game::{Event, Match, Outcome, Ring, Seats, Stage, END, MEN, PASSAGE, SEATS, WON_END};
use hand::Hand;
use std::f64::consts::TAU;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: the kecak's stage on the cliff beside Pura Luhur Uluwatu, Bali (lon, lat).
pub const PLACE: (f64, f64) = (115.0849, -8.8291);

const LIGHTBOX: &str = include_str!("lightbox.wgsl");
/// Drawings a second: the 8 mm camera's 18 frames, a drawing on each (half that with Reduce Motion).
const FRAMES: f64 = 18.0;
/// The pulse's place in the passage the circle keeps alone, before anyone sits down (s).
const ALONE: f64 = 12.0;

pub struct Kecak {
    seats: Seats,
    ring: Ring,
    game: Match,
    chant: Chant,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    light: Backdrop,
    /// the drawing on the sheet now, the drawing due, and the clock that counts them
    drawn: Option<u64>,
    picture: u64,
    clock: f64,
    state: sheet::State,
    /// the end of the last passage: when, and whether it was held; when the men last sat up
    ended: Option<(f64, bool)>,
    sat_up: f64,
    /// the most the fire reached this passage, and how new the last lamp lit is
    peak: f64,
    fresh: f64,
    cut: bool,
    /// the seats someone has tapped in this match: their strips are coloured
    sat: [bool; SEATS],
    sway: f64,
    /// the last update's step (s)
    dt: f64,
    /// where each seat's arc sits left to right, for the sound
    pan: [f32; SEATS],
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

fn ease(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Kecak {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    /// Whether the match was held: all three lamps lit.
    fn won(&self) -> bool {
        matches!(
            self.game.stage(),
            Stage::Won {
                outcome: Outcome::Table { held: true },
                ..
            }
        )
    }

    /// How long the end of this passage holds every arm up before the cut-off: longer for the match.
    fn end_len(&self) -> f64 {
        if self.won() {
            WON_END
        } else {
            END
        }
    }

    /// The end of a passage, drawn: everyone's arms (0..1) and lying back (0..1).
    fn ends(&self) -> (f64, f64) {
        let Some((at, _)) = self.ended else {
            let up = ease((self.t - self.sat_up) / 0.6);
            return (0.0, 1.0 - up);
        };
        let k = self.t - at;
        let up = ease(k / 0.35);
        let back = ease((k - self.end_len()) / 0.5);
        (up * (1.0 - back), back)
    }

    /// The fire as drawn: at the end of a held passage it flares past the top, and it sinks while the
    /// circle lies back. The match's flare is the greatest of all, far past any call's, and it burns on
    /// high while the circle lies by its three lamps.
    fn shown_fire(&self) -> f64 {
        match self.ended {
            Some((at, held)) => {
                let k = self.t - at;
                let end = self.end_len();
                let (base, rest) = match (held, self.won()) {
                    (true, true) => (1.12 + 0.68 * ease(k / 0.8), 0.55),
                    (true, false) => (1.12, 0.35),
                    _ => (self.chant.fire, 0.35),
                };
                if k < end {
                    base
                } else {
                    base * (rest + (1.0 - rest) * (-(k - end) * 1.5).exp())
                }
            }
            None => self.chant.fire,
        }
    }

    fn snapshot(&mut self) {
        let (all_up, back) = self.ends();
        let mut s = sheet::State {
            pos: self.chant.pos,
            fire: self.shown_fire(),
            peak: self.peak,
            sway: self.sway,
            all_up,
            back,
            held: self.game.held().0,
            fresh: self.fresh,
            won: self.won(),
            glory: match (self.won(), self.ended) {
                (true, Some((at, _))) => ease((self.t - at) / 0.8),
                _ => 0.0,
            },
            picture: self.picture,
            ..Default::default()
        };
        for (i, p) in self.chant.parts.iter().enumerate() {
            let part = &mut s.parts[i];
            part.kept = match p.keeper {
                Keeper::Circle => sheet::Kept::Circle,
                Keeper::Person { .. } => sheet::Kept::Person,
                Keeper::Dropped { .. } => sheet::Kept::Quiet,
            };
            for k in 0..MEN {
                part.counts[k] = self.chant.calls_on(i, k as i64);
            }
            part.men = p.men;
            part.hits = p.hits;
            part.gaps = p.gaps;
            part.clashes = p.clashes;
            part.sat = self.sat[i];
            part.lift = p.lift;
            part.answer = p.answer;
        }
        self.state = s;
    }

    fn paint(&mut self, ctx: &mut Ctx) {
        let seed = if self.still { 7 } else { self.picture };
        let size = self.points();
        let mut h = Hand::new(&mut self.painter, self.ppp, seed);
        sheet::paint(&mut h, &self.ring, &self.state, size);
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
                    pan: self.pan[seat.min(SEATS - 1)],
                    strength: strength as f32 * if person { 0.85 } else { 0.62 },
                    men: if person {
                        3 + (fire * 4.0) as u8
                    } else {
                        2 + (fire * 2.0) as u8
                    },
                    clash: false,
                },
                Call::Clash { seat } => sound::Hit::Cak {
                    pan: self.pan[seat.min(SEATS - 1)],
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

    /// What the match did: a passage begun, a passage ended, the match over.
    fn events(&mut self, ctx: &mut Ctx) {
        for ev in self.game.take_events() {
            // (KECAK_LOG=1 prints when each passage begins and ends: how tools/toys/kecak/plans.py times
            // its people)
            if std::env::var_os("KECAK_LOG").is_some() {
                eprintln!("kecak {ev:?} at {:.3}", self.t);
            }
            if new_match(&ev) {
                self.sat = [false; SEATS];
            }
            match ev {
                Event::Go => {
                    self.chant.restart();
                    // begun by itself after a held passage: its first pulse fell when the pause ran out,
                    // between two frames (the update's step comes after this)
                    if let Some((at, _)) = self.ended {
                        let go = at + game::rules().point_pause;
                        self.chant.pos =
                            ((self.t - go).clamp(0.0, 0.25) - self.dt) * chant::RATE[0];
                    }
                    self.peak = 0.0;
                    if self.ended.take().is_some() {
                        self.sat_up = self.t;
                    }
                    self.cut = false;
                }
                Event::Point(Outcome::Table { held }) => {
                    self.ended = Some((self.t, held));
                    self.sound.hit(sound::Hit::Cry { top: held });
                    if held {
                        self.fresh = 1.0;
                    }
                }
                Event::Won(Outcome::Table { held: true }) => {
                    ctx.feel(toy_kit::chrome::Haptic::Thud)
                }
                _ => {}
            }
        }
    }

    /// The end of a passage, heard: every arm up and the calls rolling round the whole circle, then the
    /// cut-off.
    fn ending(&mut self, ctx: &mut Ctx, dt: f64) {
        let Some((at, _)) = self.ended else {
            return;
        };
        let k = self.t - at;
        if k < self.end_len() {
            let rate = 2.0 * chant::RATE[1];
            let (a, b) = (((k - dt) * rate).floor(), (k * rate).floor());
            if b > a {
                let seat = (b as usize * 5) % SEATS;
                self.sound.hit(sound::Hit::Cak {
                    pan: self.pan[seat],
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

    /// Seconds into the passage the pulse's rate follows.
    fn seconds_in(&self) -> f64 {
        if self.game.playing() {
            self.game.round_time()
        } else {
            ALONE
        }
    }

    /// The round being played: held when the fire reaches the top, lost when its time runs out.
    fn judge(&mut self) {
        if !self.game.playing() {
            return;
        }
        self.peak = self.peak.max(self.chant.fire);
        if self.chant.topped {
            self.game.point(Outcome::Table { held: true });
        } else if self.game.round_time() > PASSAGE {
            self.game.point(Outcome::Table { held: false });
        }
    }

    /// Where a seat's counts are, in points (for the plans and the demo): the middle of its strip.
    fn seat_pt(&self, i: usize) -> [f64; 2] {
        let a = self.ring.along(i, 0.5);
        self.ring.at(a, self.ring.row(a))
    }

    fn lay_out(&mut self) {
        let size = self.points();
        self.seats.resize(size);
        self.ring = Ring::new(&self.seats, size);
        for i in 0..SEATS {
            let p = self.ring.at(self.ring.along(i, 0.5), 1.0);
            self.pan[i] = (((p[0] - self.ring.centre[0]) / self.ring.axes[0]) * 0.85) as f32;
        }
    }
}

impl Toy for Kecak {
    // (the light box's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.light.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let light = Backdrop::textured(&ctx.gpu, "kecak light box", LIGHTBOX, &sheet.view);
        let ppp = ctx.ppp.max(0.1);
        let pts = [size[0] as f64 / ppp, size[1] as f64 / ppp];
        let seats = Seats::facing(SEATS, pts);
        let ring = Ring::new(&seats, pts);
        // it opens mid-chant: the circle already calling, the fire burning low
        let mut chant = Chant::new();
        chant.pos = ALONE * Chant::rate(ALONE * 0.5);
        chant.calls.clear();
        let mut k = Kecak {
            seats,
            ring,
            game: Match::new(game::rules()),
            chant,
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            light,
            drawn: None,
            picture: 0,
            clock: 0.0,
            state: sheet::State::default(),
            ended: None,
            sat_up: -10.0,
            peak: 0.0,
            fresh: 0.0,
            cut: false,
            sat: [false; SEATS],
            sway: 0.0,
            dt: 0.0,
            pan: [0.0; SEATS],
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
        };
        k.lay_out();
        Ok(k)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.lay_out();
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.light = Backdrop::textured(&ctx.gpu, "kecak light box", LIGHTBOX, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn paused(&mut self) {
        self.seats.lift_all();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let Some(seat) = self.seats.finger(&e) else {
            return;
        };
        if e.phase != Touch::Down || !e.t.is_finite() {
            return;
        }
        let t = e.t.max(self.t);
        let was = self.game.playing();
        self.game.touch(t);
        if !was && self.game.playing() {
            // a new passage, from this touch: the touch, between two frames, is this seat's first call
            self.events(ctx);
            self.chant.pos = opening(&self.chant, seat, t - self.t);
        }
        if self.game.playing() {
            let rate = Chant::rate(self.seconds_in());
            self.chant.tap(seat, t - self.t, rate);
            self.sat[seat.min(SEATS - 1)] = true;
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
        self.dt = dt;
        self.game.update(t);
        self.events(ctx);
        // the match's end stands a while, then the circle sits up and chants on alone
        if let Stage::Won { for_s, .. } = self.game.stage() {
            if for_s > game::AFTER {
                self.game.restart();
                self.chant.restart();
                self.ended = None;
                self.sat = [false; SEATS];
                self.sat_up = t;
                self.peak = 0.0;
            }
        }
        let chanting = self.ended.is_none();
        self.chant.run(dt, self.seconds_in(), chanting);
        self.judge();
        if std::env::var_os("KECAK_LOG").is_some() && (t - dt).floor() != t.floor() {
            eprintln!(
                "kecak t {t:.1} fire {:.2} people {} pos {:.1}",
                self.chant.fire,
                self.chant.people(),
                self.chant.pos
            );
        }
        self.events(ctx);
        self.ending(ctx, dt);
        self.voice();
        self.fresh = (self.fresh - dt / 2.5).max(0.0);
        self.sound.set(
            self.shown_fire(),
            chanting,
            self.game.round_time() / PASSAGE,
        );
        // the circle sways once every two cycles
        let rate = Chant::rate(self.seconds_in());
        self.sway = (self.sway + dt * rate / 16.0 * TAU) % TAU;
        let frames = if self.still { FRAMES * 0.5 } else { FRAMES };
        self.clock += dt * frames;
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
        let mut r = hand::Rng::new(self.picture ^ 0x5117);
        let (weave, look) = if self.still {
            ([0.0, 0.0], 1.0)
        } else {
            (
                [0.35 * self.ppp * r.signed(), 0.5 * self.ppp * r.signed()],
                1.0 + 0.015 * r.signed(),
            )
        };
        let c = self.ring.centre;
        let params = BackdropParams {
            time: (self.t % 1000.0) as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (c[0] * self.ppp) as f32,
                (c[1] * self.ppp) as f32,
                (self.ring.axes[0].min(self.ring.axes[1]) * self.ppp) as f32,
                if self.still {
                    7.0
                } else {
                    (self.picture % 10_000) as f32
                },
                weave[0] as f32,
                weave[1] as f32,
                look as f32,
                self.ppp as f32,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.light
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    // the fire and the seats sat at (an older save has only the fire), then the match
    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {}\n{}",
            self.chant.fire,
            save_sat(&self.sat),
            self.game.save()
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut lines = saved.splitn(2, '\n');
        let mut first = lines.next().unwrap_or("").split_whitespace();
        if let Some(f) = first.next().and_then(|s| s.parse::<f64>().ok()) {
            if f.is_finite() {
                self.chant.fire = f.clamp(0.0, chant::CHORUS_FIRE + 0.1);
            }
        }
        let sat = first.next().map(restored_sat);
        if let Some(m) = lines.next().and_then(Match::restored) {
            if m.rules().players == SEATS {
                self.game = m;
                self.sat = sat.unwrap_or_default();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = (0..SEATS)
            .map(|i| (format!("seat{i}"), self.seat_pt(i)))
            .collect();
        out.push(("fire".into(), self.ring.centre));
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
            name: "8 mm animation on newsprint",
            maker: "Dwi Koendoro and I Santosa",
            place: "Jakarta",
            year: 1974,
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

/// Where the pulse stands as a touch `ahead` s past the last step starts a passage from `seat`: so the
/// touch lands on that seat's first call (on the beat for polos and sanglot, just after it for sangsih).
fn opening(chant: &Chant, seat: usize, ahead: f64) -> f64 {
    chant.first_call(seat) as f64 - ahead * chant::RATE[0]
}

/// Whether the match's event `ev` begins a new match (its first passage): every seat's strip back to pencil.
fn new_match(ev: &Event) -> bool {
    matches!(ev, Event::Started(1))
}

/// The seats sat at, saved: a 1 or 0 a seat.
fn save_sat(sat: &[bool; SEATS]) -> String {
    sat.iter().map(|&s| if s { '1' } else { '0' }).collect()
}

fn restored_sat(s: &str) -> [bool; SEATS] {
    let mut sat = [false; SEATS];
    for (o, c) in sat.iter_mut().zip(s.chars()) {
        *o = c == '1';
    }
    sat
}

const DEMO: &str = "The kecak at Uluwatu. Tap as the ring lands on your circles.";

const RULES_TEXT: [&str; 4] = [
    "The kecak at Uluwatu, in Bali: a circle of men round a fire, chanting cak.",
    "Who keeps the sound going? No part alone: three call at different moments, filling each other's gaps.",
    "The rules are above.",
    "Sit by an arc and tap as the ring lands on your circles. Together, bring the fire to the top to light a lamp; light all three.",
];

/// The demo's ghost fingers: three neighbouring arcs, each tapping its own counts for a few seconds,
/// timed from the pulse as it will be when the demo plays (a fresh passage starts at the first tap).
fn demo_taps(k: &Kecak) -> Vec<info::Stroke> {
    let fresh = !k.game.playing();
    let (pos0, into0) = if fresh {
        (0.0, 0.0)
    } else {
        (k.chant.pos, k.game.round_time())
    };
    let start = 0.5;
    let mut taps = Vec::new();
    for seat in [0usize, 1, 5] {
        let at = k.seat_pt(seat);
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

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Animation on a dish rack",
            "Dwi Koendoro and I Santosa, Jakarta, 1974",
            "Newsprint on a light box made from an old dish rack, lit by a kerosene lamp, a little tablecloth plastic for cels, an 8 mm camera.",
        )
        .at(106.85, -6.21)
        .see(
            "Read Gotot Prakosa's history",
            "https://imaji.ikj.ac.id/index.php/IMAJI/article/download/237/183/949",
        ),
        Exhibit::sound(
            "A tape recorder in the field",
            "David Lewiston, Bali, 1966",
            "A battery tape recorder with five-inch reels and two borrowed microphones. His Golden Rain LP, 1969, carried a kecak far from Bali.",
        )
        .at(115.19, -8.41)
        .see(
            "Read the interview",
            "https://tapeop.com/interviews/57/david-lewiston",
        ),
        Exhibit::real(
            "Kecak: The Music",
            "Kendra Stepputat, Kecak and Cultural Tourism on Bali",
            "Thirty to 150 singers, the pengecak. Their interlocking cak calls are the base of the whole performance.",
        )
        .here()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_passage_started_from_any_seat_opens_with_a_true_call() {
        for seat in 0..SEATS {
            let mut c = Chant::new();
            c.restart();
            c.calls.clear();
            let ahead = 0.03;
            c.pos = opening(&c, seat, ahead);
            let fire = c.fire;
            c.tap(seat, ahead, chant::RATE[0]);
            assert!(
                c.calls.iter().all(|k| !matches!(k, Call::Clash { .. })),
                "seat {seat}: {:?}",
                c.calls
            );
            assert!(c.fire > fire, "seat {seat}");
        }
    }

    #[test]
    fn a_touch_that_starts_the_next_match_clears_the_seats() {
        let r = game::rules();
        let mut m = Match::new(r);
        m.touch(0.0);
        let mut t = 0.0;
        for _ in 0..game::HELD {
            m.point(Outcome::Table { held: true });
            t += r.point_pause + 1.0;
            m.update(t);
        }
        assert!(matches!(m.stage(), Stage::Won { .. }));
        let _ = m.take_events();
        m.touch(t + r.won_pause + 0.1);
        assert!(m.playing());
        assert!(
            m.take_events().iter().any(new_match),
            "a touch's new match clears the seats"
        );
    }

    #[test]
    fn the_seats_sat_at_come_back_and_an_old_save_has_none() {
        let sat = [true, false, true, false, false, true];
        assert_eq!(restored_sat(&save_sat(&sat)), sat);
        assert_eq!(restored_sat(""), [false; SEATS]);
    }
}
