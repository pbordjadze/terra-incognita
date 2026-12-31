//! Ringing (a working title): the ring of eight bells at St Peter & St Paul, Boughton under Blean, Kent,
//! rung full circle by whoever is round the table and the tower's band, seen from the middle of the ringing
//! circle looking up the ropes. Each bell strikes once in every row; in the changes the order moves by
//! neighbours swapping places, row by row (`tower.rs`). A touch is rounds, the plain hunt until it comes
//! round, rounds and stand; struck well by hand, it gilds an arc of the garland round the ceiling's rose,
//! and the rose's petals show each row as it is struck (`game.rs`, `marks.rs`).
//!
//! Every finger counts: a finger coming down near a rope takes it from the band's ringer (whose hands let go
//! and slide away), marks it in that rope's own colour, and pulls it, on time if its disc has just filled.
//! Ropes no one holds are rung by the band; a rope dropped for two blows goes back to them.
//!
//! Drawn as Smallfilms made Ivor the Engine at Blean, a few miles away: watercolour on cardboard cut-outs,
//! moved by hand a frame at a time under a 16 mm camera (`cut.rs`, `scene.rs`, `hands.rs`, `camera.rs`).
//! Its sound is the bells' own partials, the ropes, and the calls on a bassoon (`sound.rs`).

pub mod camera;
pub mod cut;
pub mod game;
pub mod hands;
pub mod marks;
pub mod rose;
pub mod scene;
pub mod sound;
pub mod tower;

use camera::{Camera, HZ, MOVES};
use cut::Stand;
use game::{Match, Outcome, Ringers, Stage};
use scene::{BellPose, PlacePose, Pose, View};
use sound::{Hit, Phrase, Sound};
use tower::{Call, Event, Holder, Tower, N};
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// St Peter & St Paul, Boughton under Blean (Dove's Guide: 51.28929, 0.93531), as (lon, lat).
pub const PLACE: (f64, f64) = (0.93531, 51.28929);

/// Fingers followed at once (ten on a table, and room to spare).
const FINGERS: usize = 16;
/// How long the gilding of a petal takes (s).
const GILD_S: f64 = 1.4;
/// How long the gold leaf takes to fall (s).
const FALL_S: f64 = 3.0;
/// How long a lost touch's petals take to come off the rose and fall (s).
const LOST_S: f64 = 2.6;

pub struct Ringing {
    tower: Tower,
    round: Match,
    ringers: Ringers,
    /// when the last touch ended, and how: held (gilded), lost (the gold off) or neither
    ended_at: f64,
    ended: Option<bool>,
    /// the run of touches held that a bad touch has just ended (its gold coming off)
    lost_run: u32,
    /// the table's best striker in the touch just ended
    best: Option<usize>,
    /// a lost touch's bells, rung down muffled: when, which
    muffled: Vec<(f64, usize)>,
    sound: Sound,
    camera: Camera,
    stand: Stand,
    work: Vec<[f32; 2]>,
    view: View,
    pose: Pose,
    /// each bell's band ringer's hands on the rope (1) or gone (0)
    hands: [f32; N],
    /// when each bell was last struck well by hand (for the chalk off its sally)
    good_at: [f64; N],
    /// fingers down, and the rope each took
    fingers: Vec<(u64, usize)>,
    placed: i64,
    laid: Option<i64>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Ringing {
    fn pan(b: usize) -> f32 {
        scene::angle(b).cos() * 0.8
    }

    /// One of the tower's events heard (and felt): true if it was the bells being stood.
    fn hear_one(&mut self, ctx: &mut Ctx, e: Event, t: f64) -> bool {
        match e {
            Event::Strike {
                bell,
                err,
                by_hand,
                clash,
            } => {
                let vel = if by_hand { 0.95 } else { 0.78 } + if clash { 0.15 } else { 0.0 };
                self.sound.hit(Hit::Bell {
                    bell,
                    vel,
                    pan: Self::pan(bell),
                });
                if by_hand && err.abs() < tower::GOOD {
                    self.good_at[bell] = t;
                }
            }
            Event::Pull { bell, by_hand } => {
                self.sound.hit(Hit::Pull {
                    vel: if by_hand { 0.9 } else { 0.45 },
                    pan: Self::pan(bell),
                });
                if by_hand {
                    ctx.haptic();
                }
            }
            Event::Grab { bell } => self.sound.hit(Hit::Pull {
                vel: 0.35,
                pan: Self::pan(bell),
            }),
            Event::Call(c) => self.sound.hit(Hit::Call(match c {
                Call::LookTo => Phrase::LookTo,
                Call::Go => Phrase::Go,
                Call::ThatsAll => Phrase::ThatsAll,
                Call::Stand => Phrase::Stand,
            })),
            Event::Stood => return true,
        }
        false
    }

    /// The tower's events into sound, haptics and the round.
    fn hear(&mut self, ctx: &mut Ctx, t: f64) {
        let mut stood = false;
        let mut events = std::mem::take(&mut self.tower.events);
        for e in events.drain(..) {
            stood |= self.hear_one(ctx, e, t);
        }
        self.tower.events = events;
        if stood && self.round.playing() {
            self.end_touch(t);
        }
        for e in self.round.take_events() {
            match e {
                game::Event::Started(_) => self.sound.hit(Hit::Call(Phrase::LookTo)),
                game::Event::Go => self.tower.begin(t + 0.35),
                game::Event::Point(Outcome::Table { held: true }) => {
                    self.sound.hit(Hit::Call(Phrase::Gilded))
                }
                game::Event::Won(Outcome::Table { held: true }) => {
                    self.sound.hit(Hit::Call(Phrase::Rose))
                }
                game::Event::Won(Outcome::Table { held: false }) => {
                    self.sound.hit(Hit::Call(Phrase::Lost))
                }
                _ => {}
            }
        }
    }

    /// The bells are stood: the touch is scored, and its result shown.
    fn end_touch(&mut self, t: f64) {
        let well = self.tower.well_struck();
        let blows = self.tower.tally[0];
        let (held, _) = self.round.held();
        let outcome = game::outcome(blows, well);
        if outcome == Outcome::Draw && held == 0 {
            // the band rang it: the round is over, and straight into the next with no result to wait on
            self.round.point(outcome);
            self.round.restart();
            self.round.touch(t);
            self.ended = None;
            return;
        }
        self.lost_run = held;
        self.round.point(outcome);
        self.ended_at = t;
        self.ended = (outcome != Outcome::Draw).then_some(well);
        let top = (0..N)
            .filter(|&b| self.ringers.claimed[b])
            .max_by_key(|&b| self.tower.good[b]);
        self.best = top.filter(|&b| well && self.tower.good[b] > 0);
        if !well && outcome != Outcome::Draw {
            // fired out: every rope jerked at once, and the bells rung down muffled, the tenor first
            for (k, bell) in self.tower.bells.iter_mut().enumerate() {
                bell.clashed = t + 0.05 * k as f64;
            }
            for k in 0..N {
                let jag = 0.07 * cut::hash(k as f32, 3.0) as f64;
                self.muffled
                    .push((t + 0.6 + 0.21 * k as f64 + jag, N - 1 - k));
            }
        }
    }

    fn pose_now(&mut self, t: f64) -> Pose {
        let since = t - self.ended_at;
        let (held, _) = self.round.held();
        let won = matches!(self.round.stage(), Stage::Won { .. });
        let mut pose = Pose {
            garland: held,
            seed: self.placed as u32,
            ..Pose::default()
        };
        // the result's moment: the rose and the marks come up big, and go back as the next touch is called
        let showing = !self.round.playing() && self.ended.is_some();
        if showing && self.ended == Some(true) {
            let hold = if won {
                game::AGAIN
            } else {
                game::rules().point_pause
            };
            let up = (since / 0.5).clamp(0.0, 1.0);
            let down = ((hold + 0.3 - since) / 0.6).clamp(0.0, 1.0);
            pose.big = up.min(down) as f32;
        }
        match self.ended {
            Some(true) if showing => {
                pose.gilding = ((since - 0.3) / GILD_S).clamp(0.0, 1.0) as f32;
            }
            Some(false) if showing && won => {
                // the run so far, and its gold coming off
                pose.garland = self.lost_run;
                pose.lost = ((since - 0.2) / LOST_S).clamp(0.0, 1.0) as f32;
            }
            _ => pose.gilding = 1.0,
        }
        // gold leaf falls only from a rose being gilded
        let fall = (since - 0.3) / FALL_S;
        if showing && self.ended == Some(true) && (0.0..1.0).contains(&fall) {
            pose.flecks = fall.max(1e-3) as f32;
            pose.fleck_n = if won { 64 } else { 40 };
        }
        // a lost touch's petals, once fallen, stay off until the next touch strikes its own
        let fallen = self.ended == Some(false) && !(showing && won);
        self.places_now(&mut pose, t, fallen);
        for b in 0..N {
            let (phi, jerk) = self.tower.rope(b, t);
            let bell = self.tower.bells[b];
            let since = (t - bell.pulled).max(0.0);
            // the rope swings a little round the circle after each pull, more after a clash
            let clash = (1.0 - (t - bell.clashed) / 1.2).clamp(0.0, 1.0);
            let swing = 0.035 * (-since / 1.4).exp() + 0.12 * clash;
            let sway = swing * (std::f64::consts::TAU * 0.8 * since + b as f64).sin();
            let puff = (t - self.good_at[b]) / 0.5;
            let cue = self.tower.cue(b, t) as f32;
            pose.bells[b] = BellPose {
                claimed: self.ringers.claimed[b],
                own: matches!(bell.holder, Holder::Hand { .. }),
                cue,
                good: self.tower.good[b],
                best: self.best == Some(b),
                phi: phi as f32,
                jerk: jerk as f32,
                hand: self.hands[b],
                sway: sway as f32,
                puff: if (0.0..1.0).contains(&puff) {
                    puff as f32
                } else {
                    0.0
                },
            };
        }
        pose
    }

    /// The row's petals: which are struck, by which bell, from where it swings and how long ago.
    fn places_now(&self, pose: &mut Pose, t: f64, fallen: bool) {
        let row = self.tower.places.iter().map(|p| p.row).max().unwrap_or(0);
        for k in 0..N {
            let p = self.tower.places[k];
            // where this bell struck in the row before: a petal that moved swings across from there
            let from = p
                .row
                .checked_sub(1)
                .and_then(|r| self.tower.rows.get(r))
                .and_then(|(prev, _)| prev.iter().position(|&x| x as usize == p.bell))
                .unwrap_or(k);
            pose.places[k] = PlacePose {
                lit: p.row == row && !(fallen && p.at <= self.ended_at),
                bell: p.bell,
                from,
                age: (t - p.at).clamp(0.0, 10.0) as f32,
                good: p.good,
            };
        }
    }

    fn lay(&mut self, ctx: &mut Ctx) {
        let view = self.view;
        let key = (self.size[0] as u64) << 32 | self.size[1] as u64;
        self.stand.still(key, |st| scene::set(st, &view));
        scene::moving(&mut self.stand, &view, &self.pose, &mut self.work);
        self.camera.lay(&ctx.gpu, &self.stand);
    }

    fn grip_pt(&self, b: usize) -> [f64; 2] {
        let g = self.view.grip(b);
        [g[0] as f64 / self.ppp, g[1] as f64 / self.ppp]
    }
}

impl Toy for Ringing {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp;
        let mut round = Match::new(game::rules());
        // it opens with the band already ringing rounds
        round.touch(-game::rules().countdown);
        round.update(0.0);
        drop(round.take_events());
        let mut tower = Tower::new();
        tower.begin(0.3);
        Ok(Ringing {
            tower,
            round,
            ringers: Ringers::default(),
            ended_at: -100.0,
            ended: None,
            best: None,
            muffled: Vec::with_capacity(N),
            lost_run: 0,
            sound: Sound::default(),
            camera: Camera::new(&ctx.gpu, size, ppp as f32),
            stand: Stand::new(ppp as f32),
            work: Vec::with_capacity(64),
            view: View::new(size, ppp as f32),
            pose: Pose::default(),
            hands: [1.0; N],
            good_at: [-10.0; N],
            fingers: Vec::with_capacity(FINGERS),
            placed: -1,
            laid: None,
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.view = View::new(self.size, ctx.ppp as f32);
        self.stand.ppp = ctx.ppp as f32;
        self.stand.shadow = [1.4 * ctx.ppp as f32, 2.0 * ctx.ppp as f32];
        self.stand.forget();
        self.camera.resize(&ctx.gpu, self.size, ctx.ppp as f32);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                let p = [(e.x * self.ppp) as f32, (e.y * self.ppp) as f32];
                if !p[0].is_finite() || !p[1].is_finite() {
                    return;
                }
                let b = self.view.rope_at(p);
                if self.fingers.len() < FINGERS {
                    self.fingers.push((e.id, b));
                }
                self.ringers.claim(b, &mut self.round);
                if self.round.playing() {
                    self.tower.touch(b, e.t.max(self.t));
                } else {
                    // a touch while the bells are stood takes hold of the rope (and from rest calls "Look
                    // to"): the rope is theirs from the next touch's first blow
                    self.round.touch(self.t);
                    if self.tower.bells[b].holder == Holder::Band {
                        self.tower.bells[b].holder = Holder::Hand { misses: 0 };
                    }
                    self.tower.events.push(Event::Grab { bell: b });
                }
                self.hear(ctx, self.t);
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => self.fingers.retain(|f| f.0 != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.round.update(t);
        if let Stage::Won { for_s, .. } = self.round.stage() {
            let again = if self.ended == Some(false) {
                game::AGAIN_LOST
            } else {
                game::AGAIN
            };
            if for_s > again {
                // the result admired: the band starts again by itself
                self.round.restart();
                self.round.touch(t);
            }
        }
        if self.round.playing() && !self.tower.ringing {
            // a match restored mid-touch: the band sets off again
            self.tower.begin(t + 0.35);
        }
        self.tower.run(t);
        self.hear(ctx, t);
        while let Some(k) = self.muffled.iter().position(|m| m.0 <= t) {
            let (_, bell) = self.muffled.swap_remove(k);
            self.sound.hit(Hit::Muffled {
                bell,
                pan: Self::pan(bell),
            });
        }
        let k = (dt / 0.45).clamp(0.0, 1.0) as f32;
        for b in 0..N {
            let on = self.tower.bells[b].holder == Holder::Band && self.tower.on[tower::BAND];
            let target = if on { 1.0 } else { 0.0 };
            self.hands[b] += (target - self.hands[b]) * k;
        }
        let rate = if self.still { MOVES / 2.0 } else { MOVES };
        let p = (t * rate).floor() as i64;
        if p != self.placed {
            self.placed = p;
            self.pose = self.pose_now(t);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.laid != Some(self.placed) {
            self.lay(ctx);
            self.laid = Some(self.placed);
        }
        let e = (self.t * HZ).floor() as i64;
        self.camera
            .shoot(&ctx.gpu, target, [ctx.width, ctx.height], e, self.still);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: String = self
            .tower
            .on
            .iter()
            .map(|&o| if o { '1' } else { '0' })
            .collect();
        Some(format!("{on} {}", self.round.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let (on, m) = saved.split_once(' ').unwrap_or((saved, ""));
        for (i, c) in on.chars().take(3).enumerate() {
            self.tower.on[i] = c != '0';
        }
        if let Some(m) = Match::restored(m) {
            // the ringers round the table are whoever touches next: the match's seats start again
            if m.rules().play == game::Play::Together && m.rules().first_to == N as u32 {
                self.round = m;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> = (0..N)
            .map(|b| (format!("bell-{}", b + 1), self.grip_pt(b)))
            .collect();
        out.push(("treble".into(), self.grip_pt(0)));
        out.push(("tenor".into(), self.grip_pt(N - 1)));
        let c = self.view.c;
        out.push((
            "middle".into(),
            [c[0] as f64 / self.ppp, c[1] as f64 / self.ppp],
        ));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        // the tenor's rope, at a bell's pace: a blow every row
        let at = self.grip_pt(N - 1);
        let row = N as f64 * tower::BEAT + 0.5 * tower::BEAT;
        let taps = (0..4)
            .map(|k| Stroke::tap(0.5 + k as f64 * row, at))
            .collect();
        Some(Demo::new(
            "Eight bells rung in turn. Tap your rope as its disc fills.",
            taps,
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "The ring of eight at Boughton under Blean, in Kent. Each bell strikes once a row. How does the order change?",
            "Only by neighbours swapping places, until the rows come round. The rose's petals show each row as it is struck. The rules are above.",
            "Tap a rope to take it, then tap as its disc fills. Ring the touch well and the garland is gilded. The band rings the rest.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Ivor the Engine",
            maker: "Oliver Postgate and Peter Firmin, Smallfilms",
            place: "Blean, Kent",
            year: 1959,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&tower::RULES, &self.tower.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.tower.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Ringing);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Ivor the Engine",
            "Smallfilms: Oliver Postgate and Peter Firmin, Blean, Kent, 1959",
            "Card cut-outs painted in watercolour, held with pins and Blu-Tack, moved by hand a frame at a time under a 16 mm camera, in a cowshed.",
        )
        .at(1.03, 51.31)
        .see("Read about it", "https://en.wikipedia.org/wiki/Ivor_the_Engine"),
        Exhibit::sound(
            "The music of Ivor the Engine",
            "Vernon Elliott, bassoonist, for Smallfilms, 1959",
            "His bassoon led the tunes. Here it plays the calls, and the bells sound from their own partials.",
        )
        .at(1.03, 51.31)
        .see("Read about him", "https://en.wikipedia.org/wiki/Vernon_Elliott"),
        Exhibit::real(
            "Change ringing",
            "England, from the seventeenth century",
            "Each bell strikes once a row and moves at most one place, so a band rings thousands of rows with no music written down.",
        )
        .here()
        .see("Learn to ring", "https://cccbr.org.uk/bellringing/learn/"),
        Exhibit::place(
            "St Peter & St Paul, Boughton under Blean, Kent",
            "Eight bells, the tenor 11 cwt in F sharp; four cast in 1775",
            "The band practises on Tuesday evenings. Dove's Guide says to check first, then listen from the churchyard.",
        )
        .see("See the bells in Dove's Guide", "https://dove.cccbr.org.uk/tower/15182"),
    ]
}
