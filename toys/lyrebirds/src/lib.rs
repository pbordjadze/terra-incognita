//! Lyrebirds (a working title): two superb lyrebirds in Sherbrooke Forest, in the Dandenong Ranges east of
//! Melbourne, a duel for two people on one phone. Most of a male's song is other birds' calls, copied
//! exactly. Here the two take turns: each sings the song so far, call for call, then adds one; a wrong copy,
//! or too long a silence, loses the round (`song.rs`). Singing from a log (a recital),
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
pub mod duel;
#[cfg(test)]
mod duel_tests;
mod look;
pub mod paper;
mod plate;
pub mod roll;
pub mod scene;
pub mod song;
pub mod sound;

use bird::{Pose, Xf};
use calls::{Mode, CALLS};
use duel::{Duel, ENCORE};
use paper::{Press, Table};
use roll::Sewn;
use scene::Lay;
use song::{Contest, Sung};
use sound::{Cmd, Sound};
use toy_kit::rounds::{Event, Match, Outcome, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: Sherbrooke Forest, Dandenong Ranges National Park (lon, lat).
pub const PLACE: (f64, f64) = (145.36, -37.885);

/// The rules as switches.
pub const RULES: [&str; 2] = ["A new call each time", "Songs, not alarm calls"];

/// How many pieces each side of the roll keeps.
const SEWN: usize = song::LONGEST + 4;

/// One bird and the seat it sings for.
#[derive(Clone, Debug)]
struct Bird {
    pose: Pose,
    /// Where he stands, 0 the log to 1 the mound.
    on_mound: f32,
    /// The call he sang last and when (for the beak, the button's lift).
    sang: (usize, f64),
    pieces: [Option<Sewn>; SEWN],
    seq: u32,
    /// The roll on his side: where it is (in pieces), how fast it runs to the next, and where it stops
    /// (at its last piece's end, or halfway through a torn one, under the arm).
    at: f32,
    speed: f32,
    stop: f32,
    /// While the other bird copies his song, where his roll is wound back to: the piece being copied
    /// now, under the arm (None: his roll runs as he sings).
    cue: Option<f32>,
    /// An encore still to sing: the calls, how many sung, when the next.
    encore: ([u8; ENCORE], usize, usize, f64),
    /// His cards: 0 lying flat (waiting) to 1 standing off the paper (his turn).
    cards: f32,
    /// 0 here to 1 turned and walked off into the forest (he lost the match).
    away: f32,
    /// The score his marks show, and when it last went up (for the beat a feather lands with).
    scored: (u32, f64),
}

impl Bird {
    fn new(seed: f32) -> Bird {
        Bird {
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
            stop: 0.0,
            cue: None,
            encore: ([0; ENCORE], 0, 0, 0.0),
            cards: 0.0,
            away: 0.0,
            scored: (0, -10.0),
        }
    }

    /// A frame of his pose: his cards, his tail, his head, where he stands.
    fn step(&mut self, now: &Now, lay: &Lay) {
        let k = |tau: f32| 1.0 - (-now.dt / tau).exp();
        if now.score != self.scored.0 {
            let up = now.score > self.scored.0;
            self.scored = (now.score, if up { now.t } else { -10.0 });
        }
        let on = |c: bool| if c { 1.0 } else { 0.0 };
        self.cards += (on(now.cards) - self.cards) * k(0.12);
        self.away += (on(now.out) - self.away) * k(0.7);
        let showing = (now.dance || now.won) && !now.lost;
        self.on_mound += (on(showing) - self.on_mound) * k(0.25);
        self.pose.fan += (on(showing) - self.pose.fan) * k(0.3);
        self.pose.droop += (on(now.lost) - self.pose.droop) * k(0.35);
        let since = (now.t - self.sang.1) as f32;
        let beak = on(since < calls::call(now.mode, self.sang.0).seconds * 0.9);
        self.pose.beak += (beak - self.pose.beak) * k(0.04);
        let head = if now.lost { -1.0 } else { on(now.turn) };
        self.pose.head += (head - self.pose.head) * k(0.2);
        self.place(now, lay, showing);
        if let Some(c) = self.cue {
            // wound back to the piece the other bird copies now, and on as he copies
            self.at += (c - self.at) * k(0.16);
        } else {
            // the roll runs back to its end after a winding, then on until the piece under the arm has passed
            let behind = self.stop - 1.0 - self.at;
            if behind > 0.0 {
                self.at += behind * k(0.1);
            }
            self.at = (self.at + self.speed * now.dt).min(self.stop);
        }
    }

    /// His dance and where his feet are: the log or the mound, a match's winner stepping on the beat, its
    /// loser turned and walking off, smaller, into the trees toward his left.
    fn place(&mut self, now: &Now, lay: &Lay, showing: bool) {
        let moving = !now.still;
        let tempo = if now.big { 5.2 } else { 3.4 };
        let tf = now.t as f32;
        self.pose.shiver = match (moving, now.big) {
            (false, _) => 0.0,
            (true, true) => 1.0,
            (true, false) => self.pose.beak * self.pose.fan,
        };
        self.pose.sway = if showing && moving {
            (tf * tempo + now.s as f32).sin() * if now.big { 1.8 } else { 1.0 }
        } else {
            0.0
        };
        self.pose.face = if now.lost { -1.0 } else { 1.0 };
        self.pose.scale = 1.8 * lay.scale() * (1.0 - 0.3 * self.away);
        let (p, m) = (lay.perch(), lay.mound());
        let u = self.on_mound;
        let mut hop = 26.0 * lay.scale() * (std::f32::consts::PI * u).sin();
        if now.big && moving {
            hop += 9.0 * lay.scale() * (tf * tempo * 0.5).sin().abs();
        }
        let at = [p[0] + (m[0] - p[0]) * u, p[1] + (m[1] - p[1]) * u + hop];
        let w = self.away;
        self.pose.at = [
            at[0] - w * lay.across * 0.3,
            at[1] + w * (lay.horizon() - at[1]) * 0.45,
        ];
    }

    fn sew(&mut self, k: usize, mode: Mode, wrong: bool, secs: f32) {
        // the roll finishes the last piece's run at once, then carries this one under the arm (unless it
        // is still running back from a winding: then it catches up)
        if self.seq as f32 - self.at < 1.5 {
            self.at = self.at.max(self.seq as f32);
        }
        let i = self.seq as usize % SEWN;
        self.pieces[i] = Some(Sewn {
            k: k as u8,
            mode,
            wrong,
            seq: self.seq,
        });
        self.speed = 1.0 / secs.max(0.1);
        self.seq = self.seq.wrapping_add(1);
        // a torn piece stops halfway under the arm, where the tear is
        self.stop = self.seq as f32 - if wrong { 0.5 } else { 0.0 };
    }
}

/// What a bird's frame needs to know of the contest.
struct Now {
    t: f64,
    dt: f32,
    still: bool,
    dance: bool,
    mode: Mode,
    /// He won the round standing (or the birds' last alone), lost it; won or lost the match.
    won: bool,
    lost: bool,
    big: bool,
    out: bool,
    /// His turn to sing; his cards up.
    turn: bool,
    cards: bool,
    score: u32,
    s: usize,
}

pub struct Lyrebirds {
    press: Press,
    table: Table,
    /// What doesn't move (the paper, the forest, the floors), laid once for a size and copied each frame.
    back: Table,
    back_for: Option<[u32; 2]>,
    outline: Vec<[f32; 2]>,
    seats: Seats,
    /// The match, the contest and who sings for each seat.
    d: Duel,
    /// The calls the birds no finger plays sang this frame (kept to reuse).
    calls: Vec<duel::Call>,
    birds: [Bird; 2],
    mode: Mode,
    on: [bool; 2],
    sound: Sound,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// The seat whose wrong copy tore the roll, and when (while the round it lost stands).
    torn: Option<(usize, f64)>,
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

    /// Seat `s` sang call `k` (a finger, or the bird by itself), and it was `sung`.
    fn heard(&mut self, ctx: Option<&mut Ctx>, s: usize, k: usize, sung: Sung) {
        let human = ctx.is_some();
        match sung {
            Sung::Ignored => {
                if human {
                    self.sound.send(Cmd::Rustle { seat: s });
                }
            }
            Sung::Wrong => {
                self.voice(s, k, 1.0, true);
                self.torn = Some((s, self.t));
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

    /// The winner sings the round's song back, quickly (`duel::sung_back` long).
    fn encore(&mut self, s: usize, song: &[u8]) {
        let n = song.len().min(ENCORE);
        let mut calls = [0u8; ENCORE];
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
        for ev in self.d.events() {
            match ev {
                Event::Started(_) => {
                    self.birds.iter_mut().for_each(|b| b.encore.1 = 0);
                    self.torn = None;
                }
                Event::Beat(_) => {
                    self.sound.send(Cmd::Beat);
                    ctx.feel(Haptic::Tick);
                }
                Event::Go => self.sound.send(Cmd::Go),
                Event::Point(Outcome::Seat(w)) | Event::Won(Outcome::Seat(w)) => {
                    if self.birds[w].encore.1 == 0 {
                        let song = self.d.contest.clone();
                        self.encore(w, song.song());
                    }
                    ctx.feel(Haptic::Soft);
                }
                _ => {}
            }
        }
    }

    /// The round in play, or the two birds alone before the first touch: the birds no finger plays sing.
    fn play(&mut self, dt: f64) {
        let mut calls = std::mem::take(&mut self.calls);
        calls.clear();
        let done = self.d.play(self.t, dt, self.mode, &mut calls);
        for c in &calls {
            self.heard(None, c.seat, c.k, c.sung);
        }
        self.calls = calls;
        if let Some((w, song)) = done {
            self.encore(w, song.song());
        }
    }

    /// Who won the round standing now (or the last of the birds alone), and who lost.
    fn standing(&self) -> Option<usize> {
        match self.d.game.stage() {
            Stage::Point {
                outcome: Outcome::Seat(w),
                ..
            }
            | Stage::Won {
                outcome: Outcome::Seat(w),
                ..
            } => Some(w),
            Stage::Ready if self.t < self.d.rest_until => self.d.alone_won,
            _ => None,
        }
    }

    /// The match's winner while he stands (the whole dance is his).
    fn champion(&self) -> Option<usize> {
        match self.d.game.stage() {
            Stage::Won {
                outcome: Outcome::Seat(w),
                ..
            } => Some(w),
            _ => None,
        }
    }

    fn animate(&mut self, dt: f64) {
        let winner = self.standing();
        let champion = self.champion();
        let open = self.d.contest.end.is_none()
            && (self.d.game.playing() || matches!(self.d.game.stage(), Stage::Ready));
        for s in 0..2 {
            let won = winner == Some(s);
            let now = Now {
                t: self.t,
                dt: dt as f32,
                still: self.still,
                dance: self.mode == Mode::Dance,
                mode: self.mode,
                won,
                lost: winner.is_some() && !won,
                big: champion == Some(s),
                out: champion.is_some() && champion != Some(s),
                turn: self.d.contest.turn == s && self.d.contest.end.is_none(),
                cards: open && self.d.contest.turn == s,
                score: self.d.game.scores().get(s).copied().unwrap_or(0),
                s,
            };
            let lay = self.lay(s);
            self.birds[s].cue = self.reading(s).map(|r| r.from as f32 + r.pos as f32 + 0.5);
            self.birds[s].step(&now, &lay);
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
            d: Duel::new(),
            calls: Vec::with_capacity(4),
            birds: [Bird::new(11.0), Bird::new(23.0)],
            mode: Mode::Recital,
            on: [true, true],
            sound: Sound::default(),
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            torn: None,
        };
        // it opens on the two already singing: a few calls into a song
        let mut c = Contest::new(0, true, 7);
        for (s, k) in [(0, 1), (1, 1), (1, 3), (0, 1), (0, 3)] {
            c.sing(s, k);
            toy.birds[s].sew(k, Mode::Recital, false, 0.6);
            toy.birds[s].at = toy.birds[s].seq as f32;
            toy.birds[s].stop = toy.birds[s].at;
        }
        c.quiet = 0.5;
        toy.d.contest = c;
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
        let q = self.seats.seat(s).to_local([e.x, e.y]);
        let card = self.lay(s).button_at([q[0] as f32, q[1] as f32]);
        if let (Some(sung), Some(k)) = (self.d.touch(s, e.t, card), card) {
            self.heard(Some(ctx), s, k, sung);
        }
        self.match_events(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.d.game.update(t);
        self.match_events(ctx);
        self.play(dt);
        self.match_events(ctx);
        self.run_encores();
        if self.torn.is_some_and(|(_, t0)| t - t0 > 0.5) && self.standing().is_none() {
            self.torn = None;
        }
        self.animate(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let fresh = self.back_for != Some(self.size);
        if fresh {
            self.lay_back();
        }
        let light = if ctx.night { 0.8 } else { 1.0 };
        let k = scene::KRAFT;
        let clear = [k[0] as f64, k[1] as f64, k[2] as f64];
        let ppp = self.ppp as f32;
        // the still table onto its plate (only when laid again or the lamp changes); then only what moves
        self.press.bake(
            &ctx.gpu,
            &self.back,
            paper::Under {
                size: self.size,
                ppp,
                light,
                clear,
            },
            fresh,
        );
        self.table.clear();
        for s in 0..2 {
            self.draw_seat(s);
        }
        self.draw_tear();
        self.press
            .load(&ctx.gpu, &self.table, self.size, ppp, light);
        self.press.draw(&ctx.gpu, target, clear);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            game: self.d.game.save(),
            contest: self.d.contest.save(),
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        if let (Some(g), Some(c)) = (
            Match::restored(&s.game),
            Contest::restored(&s.contest, self.on[0], 1),
        ) {
            if g.players() == 2 {
                self.d.game = g;
                self.d.contest = c;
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
            "Perched on a log he copies other birds' songs; dancing on his mound, tail over his head, only their alarm calls.",
            "The rules are above.",
            "Take your half: your bird wears your colour. The lit piece on the roll is the call to copy next: press its card, call for call, then add one. A wrong copy, or a long silence, loses.",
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
        museum()
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let score = self.d.game.say();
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
        if let Some(sung) = self.d.touch(s, t, Some(k)) {
            self.heard(Some(ctx), s, k, sung);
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
        self.d.contest.variety = self.on[0];
        self.d.variety = self.on[0];
        self.mode = if self.on[1] {
            Mode::Recital
        } else {
            Mode::Dance
        };
    }
}

toy_kit::ios_shell!(Lyrebirds);

/// The museum card (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Kangaroo-Pouch Method of Synchronising & Playing 8 Oscillators",
            "Percy Grainger and Burnett Cross, White Plains, 1952",
            "Graphs of coloured paper, their edges cut into hills and dales, sewn to a roll of brown wrapping paper. Arms riding the edges turn the oscillators.",
        ).at(-73.76, 41.03)
        .see(
            "Watch it at the Grainger Museum",
            "https://vimeo.com/237490377",
        ),
        Exhibit::sound(
            "Free Music",
            "Percy Grainger, 1935–61",
            "Music gliding between pitches, free of scale and beat. Each call here is a one-valve oscillator, as on his machines.",
        ).at(-73.76, 41.03)
        .see(
            "Read about the machines",
            "https://120years.net/the-free-music-machinepercy-grainger-burnett-crossusaaustralia1948-2/",
        ),
        Exhibit::real(
            "Male superb lyrebirds mimic functionally distinct heterospecific vocalizations",
            "Dalziell, Welbergen and Magrath, Animal Behaviour, 2022",
            "They followed Sherbrooke's males through the winters of 2007 to 2009. Perched, other birds' songs; dancing, only their alarm calls.",
        ).here()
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
