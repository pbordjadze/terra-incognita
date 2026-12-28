//! Lyrebirds (a working title): two superb lyrebirds in Sherbrooke Forest, in the Dandenong Ranges east of
//! Melbourne, a duel for two people on one phone. Most of a male's song is other birds' calls, copied
//! exactly. Here the two take turns: each sings the song so far, call for call, then adds one; a wrong copy,
//! or too long a silence, loses the round (`song.rs`). Singing to be heard far off (a recital, from a perch),
//! they copy other birds' songs, each call unlike the one before; dancing on the mound, the tail thrown over
//! the head, only their alarm calls (Dalziell, Welbergen & Magrath 2022; the switches).
//!
//! It is made as Percy Grainger and Burnett Cross's Free Music machines were (White Plains, 1950–52):
//! everything cut from coloured paper and laid on brown wrapping paper (`paper.rs`, `scene.rs`,
//! `bird.rs`); each call is two graphs, a pitch graph cut into hills and dales and a pink tone-strength
//! graph, sewn onto the main roll as it is sung and ridden by a tone arm, whose oscillator plays it
//! (`calls.rs`, `sound.rs`).

pub mod bird;
pub mod calls;
pub mod paper;
pub mod scene;
pub mod song;
pub mod sound;

use bird::{Pose, Xf};
use calls::{Mode, CALLS};
use paper::{Press, Table};
use scene::{Lay, Sewn};
use song::{Contest, Sung};
use sound::{Cmd, Sound};
use toy_kit::rounds::{self, Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: Sherbrooke Forest, Dandenong Ranges National Park (lon, lat).
pub const PLACE: (f64, f64) = (145.36, -37.885);

/// The rules as switches.
pub const RULES: [&str; 2] = ["A new call each time", "Songs for far away"];

/// A seat no finger has touched for this long sings by itself again (seconds).
const LET_GO: f64 = 14.0;
/// How many pieces each side of the roll keeps.
const SEWN: usize = 10;

/// One bird and the seat it sings for.
#[derive(Clone, Debug)]
struct Bird {
    /// When a finger last touched this seat (None: no one is playing it).
    held: Option<f64>,
    pose: Pose,
    /// Where he stands, 0 the log to 1 the mound.
    on_mound: f32,
    /// The call he sang last and when (for the beak, the button's lift).
    sang: (usize, f64),
    pieces: [Option<Sewn>; SEWN],
    seq: u32,
    /// The roll on his side: where it is (in pieces) and how fast it runs to the next.
    at: f32,
    speed: f32,
    /// An encore still to sing: the calls, how many sung, when the next.
    encore: ([u8; 8], usize, usize, f64),
}

impl Bird {
    fn new(seed: f32) -> Bird {
        Bird {
            held: None,
            pose: Pose {
                scale: 1.0,
                face: 1.0,
                seed,
                ..Pose::default()
            },
            on_mound: 0.0,
            sang: (0, -10.0),
            pieces: [None; SEWN],
            seq: 0,
            at: 0.0,
            speed: 1.0,
            encore: ([0; 8], 0, 0, 0.0),
        }
    }

    fn sew(&mut self, k: usize, mode: Mode, wrong: bool, secs: f32) {
        // the roll finishes the last piece's run at once, then carries this one under the arm
        self.at = self.at.max(self.seq as f32);
        let i = self.seq as usize % SEWN;
        self.pieces[i] = Some(Sewn {
            k: k as u8,
            mode,
            wrong,
            seq: self.seq,
        });
        self.speed = 1.0 / secs.max(0.1);
        self.seq = self.seq.wrapping_add(1);
    }
}

pub struct Lyrebirds {
    press: Press,
    table: Table,
    /// What doesn't move (the paper, the forest, the floors), laid once for a size and copied each frame.
    back: Table,
    back_for: Option<[u32; 2]>,
    outline: Vec<[f32; 2]>,
    seats: Seats,
    game: Match,
    contest: Contest,
    birds: [Bird; 2],
    mode: Mode,
    on: [bool; 2],
    sound: Sound,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// Before the first touch: when the two birds alone start their next song.
    rest_until: f64,
    /// ...and which of them won the last.
    alone_won: Option<usize>,
    seed: u64,
}

impl Lyrebirds {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    fn lay(&self, i: usize) -> Lay {
        let [a, d] = self.seats.seat(i).size();
        Lay {
            across: a as f32,
            deep: d as f32,
        }
    }

    fn xf(&self, i: usize) -> Xf {
        let s = self.seats.seat(i);
        let p = self.ppp as f32;
        let o = s.to_screen([0.0, 0.0]);
        let x = s.to_screen([1.0, 0.0]);
        let y = s.to_screen([0.0, 1.0]);
        Xf {
            o: [o[0] as f32 * p, o[1] as f32 * p],
            ax: [(x[0] - o[0]) as f32 * p, (x[1] - o[1]) as f32 * p],
            ay: [(y[0] - o[0]) as f32 * p, (y[1] - o[1]) as f32 * p],
        }
    }

    /// A button's middle on the screen, in points.
    fn button_pt(&self, i: usize, k: usize) -> [f64; 2] {
        let [x, y, w, h] = self.lay(i).button(k);
        self.seats
            .seat(i)
            .to_screen([(x + w * 0.5) as f64, (y + h * 0.5) as f64])
    }

    fn new_contest(&mut self, first: usize) {
        self.seed = self.seed.wrapping_add(1);
        self.contest = Contest::new(first, self.on[0], self.seed);
    }

    /// Seat `s` sings call `k` (a finger or the bird by itself).
    fn sing(&mut self, ctx: Option<&mut Ctx>, s: usize, k: usize) {
        let sung = self.contest.sing(s, k);
        let human = ctx.is_some();
        match sung {
            Sung::Ignored => {
                if human {
                    self.sound.send(Cmd::Rustle { seat: s });
                }
            }
            Sung::Wrong => {
                self.voice(s, k, 1.0, true);
                self.sound.send(Cmd::Tear { seat: s });
                if let Some(c) = ctx {
                    c.feel(Haptic::Firm);
                }
            }
            Sung::Copied | Sung::Added => {
                self.voice(s, k, 1.0, false);
                if let Some(c) = ctx {
                    c.feel(Haptic::Tick);
                }
            }
        }
    }

    /// A call heard and sewn on the roll.
    fn voice(&mut self, s: usize, k: usize, speed: f32, wrong: bool) {
        let mode = self.mode;
        self.sound.send(Cmd::Sing {
            seat: s,
            mode,
            k,
            speed,
        });
        let secs = calls::call(mode, k).seconds / speed;
        self.birds[s].sew(k, mode, wrong, secs);
        self.birds[s].sang = (k, self.t);
    }

    /// The winner sings the round's song back, quickly.
    fn encore(&mut self, s: usize) {
        let song = self.contest.song();
        let n = song.len().min(8);
        let mut calls = [0u8; 8];
        calls[..n].copy_from_slice(&song[song.len() - n..]);
        self.birds[s].encore = (calls, n, 0, self.t + 0.35);
    }

    fn run_encores(&mut self) {
        for s in 0..2 {
            let (calls, n, done, next) = self.birds[s].encore;
            if done < n && self.t >= next {
                let k = calls[done] as usize;
                self.voice(s, k, 2.2, false);
                let gap = calls::call(self.mode, k).seconds as f64 / 2.2;
                self.birds[s].encore = (calls, n, done + 1, self.t + gap);
            }
        }
    }

    fn match_events(&mut self, ctx: &mut Ctx) {
        for ev in self.game.take_events() {
            match ev {
                Event::Started(r) => {
                    self.new_contest((r as usize + 1) % 2);
                    self.birds.iter_mut().for_each(|b| b.encore.1 = 0);
                }
                Event::Beat(_) => {
                    self.sound.send(Cmd::Beat);
                    ctx.feel(Haptic::Tick);
                }
                Event::Go => self.sound.send(Cmd::Go),
                Event::Point(Outcome::Seat(w)) | Event::Won(Outcome::Seat(w)) => {
                    if self.birds[w].encore.1 == 0 {
                        self.encore(w);
                    }
                    ctx.feel(Haptic::Soft);
                }
                _ => {}
            }
        }
    }

    /// The round in play, or the two birds alone before the first touch.
    fn play(&mut self, dt: f64) {
        let stage = self.game.stage();
        let alone = matches!(stage, Stage::Ready);
        if !(alone || self.game.playing()) {
            return;
        }
        if alone && self.t < self.rest_until {
            return;
        }
        for s in 0..2 {
            let mine = !alone && self.birds[s].held.is_some();
            if !mine {
                if let Some(k) = self.contest.bird(s) {
                    self.sing(None, s, k);
                }
            }
        }
        self.contest.run(dt);
        if let Some(end) = self.contest.end {
            if alone {
                self.alone_won = end.loser().map(|l| 1 - l);
                if let Some(w) = self.alone_won {
                    self.encore(w);
                }
                self.rest_until = self.t + 3.2;
                let first = end.loser().map_or(0, |l| 1 - l);
                self.new_contest(first);
            } else {
                self.game.point(match end.loser() {
                    Some(l) => Outcome::Seat(1 - l),
                    None => Outcome::Draw,
                });
            }
        }
    }

    /// Who won the round standing now (or the last of the birds alone), and who lost.
    fn standing(&self) -> Option<usize> {
        match self.game.stage() {
            Stage::Point {
                outcome: Outcome::Seat(w),
                ..
            }
            | Stage::Won {
                outcome: Outcome::Seat(w),
                ..
            } => Some(w),
            Stage::Ready if self.t < self.rest_until => self.alone_won,
            _ => None,
        }
    }

    fn animate(&mut self, dt: f64) {
        let k = |tau: f32| 1.0 - (-(dt as f32) / tau).exp();
        let winner = self.standing();
        let turn = self.contest.turn;
        let dance = self.mode == Mode::Dance;
        for s in 0..2 {
            let lay = self.lay(s);
            let b = &mut self.birds[s];
            let won = winner == Some(s);
            let lost = winner.is_some() && !won;
            let mound = if dance || won { 1.0 } else { 0.0 };
            b.on_mound += (mound - b.on_mound) * k(0.25);
            let fan = if dance || won { 1.0 } else { 0.0 };
            b.pose.fan += (fan - b.pose.fan) * k(0.3);
            let since = (self.t - b.sang.1) as f32;
            let beak = if since < calls::call(self.mode, b.sang.0).seconds * 0.9 {
                1.0
            } else {
                0.0
            };
            b.pose.beak += (beak - b.pose.beak) * k(0.04);
            let head = if lost {
                -1.0
            } else if turn == s && self.contest.end.is_none() {
                1.0
            } else {
                0.0
            };
            b.pose.head += (head - b.pose.head) * k(0.2);
            b.pose.shiver = if self.still {
                0.0
            } else {
                b.pose.beak * b.pose.fan
            };
            b.pose.sway = if (dance || won) && !self.still {
                (self.t as f32 * 3.4 + s as f32).sin()
            } else {
                0.0
            };
            b.pose.face = if lost { -1.0 } else { 1.0 };
            b.pose.scale = 1.8 * lay.scale();
            let (p, m) = (lay.perch(), lay.mound());
            let u = b.on_mound;
            let hop = 26.0 * lay.scale() * (std::f32::consts::PI * u).sin();
            b.pose.at = [p[0] + (m[0] - p[0]) * u, p[1] + (m[1] - p[1]) * u + hop];
            // the roll runs on until the piece under the arm has passed
            let end = b.seq as f32;
            b.at = (b.at + b.speed * dt as f32).min(end);
            if let Some(h) = b.held {
                if self.t - h > LET_GO {
                    b.held = None;
                }
            }
        }
    }

    fn draw_seat(&mut self, s: usize) {
        let xf = self.xf(s);
        let lay = self.lay(s);
        let mut o = std::mem::take(&mut self.outline);
        let t = &mut self.table;
        let b = &self.birds[s];
        bird::draw(t, &xf, &b.pose, &mut o);
        let playing = self.game.playing() || matches!(self.game.stage(), Stage::Ready);
        let turn = playing && self.contest.turn == s && self.contest.end.is_none();
        let folded = if turn { self.contest.folded() } else { None };
        for k in 0..CALLS {
            let lift = if b.sang.0 == k {
                (1.0 - (self.t - b.sang.1) as f32 / 0.3).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let btn = scene::Button {
                k,
                mode: self.mode,
                tone: if turn { 1.0 } else { 0.5 },
                fold: if folded == Some(k) { 1.0 } else { 0.0 },
                lift,
            };
            scene::button(t, &xf, &lay, &btn, &mut o);
        }
        let mut pieces = [None; SEWN];
        pieces.copy_from_slice(&b.pieces);
        let list: [Sewn; SEWN] = std::array::from_fn(|i| {
            pieces[i].unwrap_or(Sewn {
                k: 0,
                mode: Mode::Recital,
                wrong: false,
                seq: u32::MAX / 2,
            })
        });
        scene::roll(t, &xf, &lay, &list, b.at, &mut o);
        if turn && self.game.playing() {
            scene::patience(t, &xf, &lay, self.contest.patience_left() as f32);
        }
        self.marks(s, &xf, &lay, &mut o);
        self.outline = o;
    }

    /// The paper, the forest and both floors: everything that stays put.
    fn lay_back(&mut self) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        let mut o = std::mem::take(&mut self.outline);
        self.back.clear();
        scene::sheet(&mut self.back, size);
        for s in 0..2 {
            let (xf, lay) = (self.xf(s), self.lay(s));
            scene::far(&mut self.back, &xf, &lay, 400.0 + 9.0 * s as f32, &mut o);
        }
        scene::trunks(&mut self.back, size, &mut o);
        for s in 0..2 {
            let (xf, lay) = (self.xf(s), self.lay(s));
            scene::ground(&mut self.back, &xf, &lay, 200.0 + 50.0 * s as f32, &mut o);
        }
        self.outline = o;
        self.back_for = Some(self.size);
    }

    /// The score as discs along the roll, and the count-in's discs punched out one a beat.
    fn marks(&mut self, s: usize, xf: &Xf, lay: &Lay, o: &mut Vec<[f32; 2]>) {
        let seat = *self.seats.seat(s);
        let first = self.game.rules().first_to;
        let score = self.game.scores().get(s).copied().unwrap_or(0);
        let inset = (lay.deep - scene::BAND - 16.0) as f64;
        let t = &mut self.table;
        for m in rounds::tally(&seat, score, first, inset, 26.0) {
            let q = seat.to_local(m.at);
            let c = [q[0] as f32, q[1] as f32];
            if m.won {
                scene::disc_at(t, xf, c, 7.0, 300.0 + c[0], o);
            } else {
                scene::ring_at(t, xf, c, 7.0, o);
            }
        }
        if let Stage::Countdown { left } = self.game.stage() {
            let n = left.ceil().clamp(0.0, 3.0) as usize;
            let y = lay.deep - scene::BAND * 0.5;
            for i in 0..3 {
                let c = [lay.arm_x() + 70.0 + 30.0 * i as f32, y];
                if i < n {
                    scene::disc_at(t, xf, c, 9.0, 310.0 + i as f32, o);
                } else {
                    scene::hole_at(t, xf, c, 9.0, o);
                }
            }
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    game: String,
    contest: String,
}

impl Toy for Lyrebirds {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let pts = [size[0] as f64 / ctx.ppp, size[1] as f64 / ctx.ppp];
        let mut toy = Lyrebirds {
            press: Press::new(&ctx.gpu),
            table: Table::new(ctx.ppp as f32),
            back: Table::new(ctx.ppp as f32),
            back_for: None,
            outline: Vec::with_capacity(256),
            seats: Seats::facing(2, pts),
            game: Match::new(Rules {
                point_pause: 2.6,
                won_pause: 2.0,
                ..Rules::duel()
            }),
            contest: Contest::new(0, true, 1),
            birds: [Bird::new(11.0), Bird::new(23.0)],
            mode: Mode::Recital,
            on: [true, true],
            sound: Sound::default(),
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            rest_until: 0.0,
            alone_won: None,
            seed: 1,
        };
        // it opens on the two already singing: a few calls into a song
        let mut c = Contest::new(0, true, 7);
        for (s, k) in [(0, 1), (1, 1), (1, 3), (0, 1), (0, 3)] {
            c.sing(s, k);
            toy.birds[s].sew(k, Mode::Recital, false, 0.6);
            toy.birds[s].at = toy.birds[s].seq as f32;
        }
        c.quiet = 0.5;
        toy.contest = c;
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.table.ppp = ctx.ppp as f32;
        self.back.ppp = ctx.ppp as f32;
        self.back_for = None;
        self.seats.resize(self.points());
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let Some(s) = self.seats.finger(&e) else {
            return;
        };
        if e.phase != Phase::Down {
            return;
        }
        let fresh = matches!(self.game.stage(), Stage::Ready | Stage::Won { .. });
        if self.game.touch(e.t) {
            if fresh && !matches!(self.game.stage(), Stage::Ready | Stage::Won { .. }) {
                // a new match: only the seat that started it is someone's, until the other is touched
                self.birds.iter_mut().for_each(|b| b.held = None);
            }
            self.birds[s].held = Some(self.t);
            self.match_events(ctx);
            return;
        }
        self.birds[s].held = Some(self.t);
        let q = self.seats.seat(s).to_local([e.x, e.y]);
        if let Some(k) = self.lay(s).button_at([q[0] as f32, q[1] as f32]) {
            self.sing(Some(ctx), s, k);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.game.update(t);
        self.match_events(ctx);
        self.play(dt);
        self.match_events(ctx);
        self.run_encores();
        self.animate(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.back_for != Some(self.size) {
            self.lay_back();
        }
        self.table.clear();
        self.table.extend_from(&self.back);
        for s in 0..2 {
            self.draw_seat(s);
        }
        let light = if ctx.night { 0.8 } else { 1.0 };
        self.press
            .load(&ctx.gpu, &self.table, self.size, self.ppp as f32, light);
        let k = scene::KRAFT;
        self.press
            .draw(&ctx.gpu, target, [k[0] as f64, k[1] as f64, k[2] as f64]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            game: self.game.save(),
            contest: self.contest.save(),
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        if let (Some(g), Some(c)) = (
            Match::restored(&s.game),
            Contest::restored(&s.contest, self.on[0], self.seed),
        ) {
            if g.players() == 2 {
                self.game = g;
                self.contest = c;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for (s, side) in ["bottom", "top"].iter().enumerate() {
            for k in 0..CALLS {
                out.push((format!("{side}{k}"), self.button_pt(s, k)));
            }
            let b = &self.birds[s];
            let q = self
                .seats
                .seat(s)
                .to_screen([b.pose.at[0] as f64, (b.pose.at[1] + 40.0) as f64]);
            out.push((side.to_string(), q));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        // one finger in each half: the bottom sings, the top copies and adds, the bottom copies and adds
        let b = |k| self.button_pt(0, k);
        let t = |k| self.button_pt(1, k);
        let taps = vec![
            info::Stroke::tap(0.3, b(0)),
            info::Stroke::tap(3.6, b(1)),
            info::Stroke::tap(4.8, t(1)),
            info::Stroke::tap(5.8, t(3)),
            info::Stroke::tap(7.0, b(1)),
            info::Stroke::tap(8.0, b(3)),
            info::Stroke::tap(9.0, b(0)),
        ];
        Some(info::Demo::new(
            "Two of you. Copy the other bird's song, then add a call.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Two superb lyrebirds in Sherbrooke Forest, Victoria. Most of a male's song is other birds' calls, copied exactly.",
            "Sung to be heard far off, they are those birds' songs, each unlike the last. Dancing on his mound, tail over his head, only their alarm calls.",
            "The rules are above.",
            "Take your half. Copy the other bird's song call for call, then add one. A wrong copy, or a long silence, loses.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Kangaroo-Pouch tone tool",
            maker: "Percy Grainger and Burnett Cross",
            place: "White Plains",
            year: 1952,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Kangaroo-Pouch Method of Synchronising & Playing 8 Oscillators",
                "Percy Grainger and Burnett Cross, White Plains, 1952",
                "Graphs of coloured paper, their edges cut into hills and dales, sewn to a roll of brown wrapping paper. Arms riding the edges turn the oscillators.",
            )
            .see(
                "Watch it at the Grainger Museum",
                "https://vimeo.com/237490377",
            ),
            Exhibit::sound(
                "Free Music",
                "Percy Grainger, 1935–61",
                "Music gliding between pitches, free of scale and beat. Each call here is a one-valve oscillator, as on his machines.",
            )
            .see(
                "Read about the machines",
                "https://120years.net/the-free-music-machinepercy-grainger-burnett-crossusaaustralia1948-2/",
            ),
            Exhibit::real(
                "Male superb lyrebirds mimic functionally distinct heterospecific vocalizations",
                "Dalziell, Welbergen and Magrath, Animal Behaviour, 2022",
                "They followed Sherbrooke's males through the winters of 2007 to 2009. Perched, other birds' songs; dancing, only their alarm calls.",
            )
            .see("Read the paper", "https://par.nsf.gov/servlets/purl/10378331"),
            Exhibit::place(
                "Sherbrooke Forest, Dandenong Ranges, Victoria",
                "An hour east of Melbourne",
                "A lyrebird here was the first wild bird recorded in Australia, on sound film, in June 1931. Walk to Sherbrooke Falls early on a winter morning.",
            )
            .see(
                "Plan a visit with Parks Victoria",
                "https://www.parks.vic.gov.au/places-to-see/parks/dandenong-ranges-national-park",
            ),
        ]
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let score = self.game.say();
        let mut out = Vec::new();
        for (s, side) in ["Near", "Far"].iter().enumerate() {
            for k in 0..CALLS {
                let name = calls::call(self.mode, k).name;
                out.push((
                    format!("{side} bird sings the {name}. {score}"),
                    self.button_pt(s, k),
                ));
            }
        }
        out
    }

    fn press(&mut self, ctx: &mut Ctx, i: usize, t: f64) {
        let (s, k) = (i / CALLS, i % CALLS);
        if s > 1 {
            return;
        }
        self.birds[s].held = Some(self.t);
        if !self.game.touch(t) {
            self.sing(Some(ctx), s, k);
        }
        self.match_events(ctx);
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        self.contest.variety = self.on[0];
        self.mode = if self.on[1] {
            Mode::Recital
        } else {
            Mode::Dance
        };
    }
}

toy_kit::ios_shell!(Lyrebirds);
