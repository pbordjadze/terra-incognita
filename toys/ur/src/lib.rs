//! The Royal Game of Ur (a working title): the Game of Twenty Squares from the royal cemetery at Ur, about
//! 2600 BC, played by Irving Finkel's rules (`game.rs`) with four tetrahedral dice thrown as real bodies
//! (`dice.rs`), on a board of shell, lapis and red limestone (`inlay.rs`), across a phone laid flat between
//! two players, or one and the toy (`engine.rs`), the board running between them (`layout.rs`). Each player
//! keeps the score with their cylinder seal (`seal.rs`, `carve.rs`, `scene.wgsl`): it is rolled one figure on
//! along a strip of wet clay at their end for each piece they bear off, seven figures the game; on their
//! throw it is lifted and turned in the hand and a lamp lights their end. An end the toy plays has its
//! player there: a clay tag sealed with a seated banqueter, its pits how deeply he plays. The sound is the game played on a lyre of the cemetery and
//! the stones' own knocks (`sound.rs`).

pub mod canvas;
pub mod carve;
pub mod dice;
pub mod engine;
pub mod eval;
pub mod game;
pub mod inlay;
pub mod layout;
pub mod pieces;
pub mod seal;
pub mod sound;
pub mod table;
pub mod touch;
mod words;

use canvas::{Canvas, ROWS};
use engine::Strength;
use game::{Game, Rules};
use layout::Layout;
use table::{Cue, Phase, Table};
use toy_kit::rounds::{Match, Outcome, Play, Stage};
use toy_kit::seats::Seats;
use toy_kit::{info, Ctx, Haptic, Phase as Finger, PointerEvent, Synth, Toy};

/// Where it is: Ur, Tell el-Muqayyar, Dhi Qar, Iraq (lon, lat).
pub const PLACE: (f64, f64) = (46.1031, 30.9626);

pub struct Ur {
    table: Table,
    hands: touch::Hands,
    layout: Layout,
    seats: Seats,
    round: Match,
    canvas: Canvas,
    sound: sound::Sound,
    t: f64,
    points: [f64; 2],
    ppp: f64,
    still: bool,
    /// The turn last told to the match.
    told: usize,
    /// When the demo game (before any touch) ended.
    demo_over: Option<f64>,
}

fn match_rules() -> toy_kit::rounds::Rules {
    toy_kit::rounds::Rules {
        players: 2,
        play: Play::Turns,
        first_to: 1,
        countdown: 0.0,
        point_pause: 1.0,
        won_pause: 2.5,
    }
}

impl Ur {
    fn lay(&mut self) {
        self.seats.resize(self.points);
        self.layout = Layout::new(self.points, self.seats.seat(0).edge);
        self.table.relay(&self.layout);
        self.hands.clear(&mut self.table);
    }

    /// The pointer's table point and the seat (side) it belongs to.
    fn where_is(&mut self, e: &PointerEvent) -> (usize, [f64; 2]) {
        let side = self.seats.finger(e).unwrap_or(0).min(1);
        (side, self.layout.at([e.x, e.y]))
    }

    fn start_game(&mut self, side: usize) {
        self.table.human = [false, false];
        self.table.human[side] = true;
        self.table.new_game(&self.layout, self.t);
        self.told = 0;
        self.demo_over = None;
    }

    /// The match told what the table did: whose turn, and the game won.
    fn keep_score(&mut self) {
        self.round.update(self.t);
        if !self.round.playing() {
            return;
        }
        let turn = self.table.turn();
        if turn != self.told {
            self.round.pass();
            self.told = turn;
        }
        if let Some(w) = self.table.game.pos.winner() {
            if matches!(self.table.phase, Phase::Over { .. }) {
                self.round.point(Outcome::Seat(w as usize));
            }
        }
        let _ = self.round.take_events();
    }

    fn rows(&self) -> [[f32; 4]; ROWS] {
        let mut r = [[0.0f32; 4]; ROWS];
        let l = &self.layout;
        let o = l.at([0.0, 0.0]);
        let ex = l.at([1.0, 0.0]);
        let ey = l.at([0.0, 1.0]);
        let f = |x: f64| x as f32;
        r[0] = [
            f(self.points[0] * self.ppp),
            f(self.points[1] * self.ppp),
            f(self.ppp),
            f(self.t % 1000.0),
        ];
        r[1] = [
            f(ex[0] - o[0]),
            f(ey[0] - o[0]),
            f(ex[1] - o[1]),
            f(ey[1] - o[1]),
        ];
        r[2] = [f(o[0]), f(o[1]), f(l.s), f(l.across)];
        r[3] = [f(l.deep), f(l.mid[0]), f(l.mid[1]), 0.0];
        let b = l.band();
        r[4] = [f(b[0]), f(b[1]), f(b[2]), f(b[3])];
        let circ = (b[3] - b[1]) * seal::AROUND as f64 / seal::TALL as f64;
        let sl = &self.table.seals;
        // the seal's own turn in the hand, wrapped to its round (the picture only needs where it is)
        let calm = if self.still { 0.3 } else { 1.0 };
        let spin = |p: usize| (sl.spin[p] * calm / circ.max(1.0)).fract() * circ;
        r[5] = [f(sl.roll[0]), f(sl.roll[1]), f(circ), 0.0];
        r[6] = [f(spin(0)), f(spin(1)), f(sl.lift[0]), f(sl.lift[1])];
        r[7] = [f(sl.lit[0]), f(sl.lit[1]), f(sl.fired[0]), f(sl.fired[1])];
        // the pieces, lowest first so the lifted are drawn over the rest
        let mut order: Vec<(usize, usize, f64)> = Vec::with_capacity(14);
        for side in 0..2 {
            for id in 0..self.table.pieces.p[side].len() {
                let pc = &self.table.pieces.p[side][id];
                let h = pc.lift + self.table.pieces.stacked(side, id) as f64 * l.s * 0.06;
                order.push((side, id, h));
            }
        }
        order.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (k, (side, id, h)) in order.into_iter().enumerate().take(14) {
            let pc = &self.table.pieces.p[side][id];
            r[8 + k] = [f(pc.at[0]), f(pc.at[1]), f(h), side as f32];
            r[22 + k] = [
                f(pc.glow * (0.6 + 0.4 * (self.t * 3.0).sin().abs())),
                0.0,
                0.0,
                1.0,
            ];
        }
        for (d, die) in self.table.dice.d.iter().enumerate() {
            for (k, c) in die.world().iter().enumerate() {
                r[36 + d * 4 + k] = [
                    f(c[0]),
                    f(c[1]),
                    f(c[2].max(0.0)),
                    dice::marked(k) as u8 as f32,
                ];
            }
        }
        if let Some((side, to)) = self.hands.lifted(&self.table) {
            let at = self.table.pieces.dest(l, side, to);
            r[52] = [f(at[0]), f(at[1]), 1.0, 1.0];
        }
        for side in 0..2 {
            let k = l.token(side);
            r[60 + side] = [
                f(k[0]),
                f(k[1]),
                (self.table.strength[side].index() + 1) as f32,
                f(self.table.seals.tag[side]),
            ];
        }
        let h = l.token_half();
        r[62] = [f(h[0]), f(h[1]), f(l.pitch()), 0.0];
        r
    }

    /// The anchor of the first piece the side to move may move (for the plans and the demo).
    /// A piece the side to move may move now, and where it would go (on the screen).
    fn movable(&self) -> Option<([f64; 2], [f64; 2])> {
        let side = self.table.turn();
        let throw = self.table.waiting_throw()?;
        let moves = self.table.game.pos.moves(&self.table.game.rules, throw);
        let from = *moves.as_slice().last()?;
        let id = self.table.pieces.on(side, from)?;
        let to = self.table.target(side, from)?;
        let l = &self.layout;
        Some((
            l.screen(self.table.pieces.p[side][id].at),
            l.screen(self.table.pieces.dest(l, side, to)),
        ))
    }
}

impl Toy for Ur {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let points = ctx.points();
        let ppp = ctx.ppp;
        let seats = Seats::facing(2, points);
        let layout = Layout::new(points, seats.seat(0).edge);
        let texels = canvas::atlas_texels();
        let canvas = Canvas::new(&ctx.gpu, &texels);
        let mut table = Table::new(&layout, Rules::default(), 0x00A1_10E5);
        // it opens on a game already going: the toy has played some throws against itself
        let mut t = 0.0;
        while (table.game.record.len() < 18 || table.phase != Phase::Rolling) && t < 240.0 {
            table.update(&layout, t, 1.0 / 30.0);
            t += 1.0 / 30.0;
        }
        table.cues.clear();
        let toff = t;
        let mut u = Ur {
            table,
            hands: touch::Hands::default(),
            layout,
            seats,
            round: Match::new(match_rules()),
            canvas,
            sound: sound::Sound::default(),
            t: 0.0,
            points,
            ppp,
            still: ctx.reduce_motion,
            told: 0,
            demo_over: None,
        };
        u.shift_clock(-toff);
        Ok(u)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.canvas.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.points = ctx.points();
        self.ppp = ctx.ppp;
        self.lay();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let (side, q) = self.where_is(&e);
        let t = e.t;
        match e.phase {
            Finger::Down => {
                match self.round.stage() {
                    Stage::Ready => {
                        if self.round.touch(t) {
                            self.start_game(side);
                            ctx.feel(Haptic::Soft);
                        }
                        return;
                    }
                    Stage::Won { .. } => {
                        self.round.touch(t);
                        if self.round.playing() {
                            let humans = self.table.human;
                            self.table.new_game(&self.layout, self.t);
                            self.table.human = humans;
                            self.table.take(side);
                            self.told = 0;
                        }
                        return;
                    }
                    _ => {}
                }
                self.hands
                    .down(&mut self.table, &self.layout, side, e.id, q, self.t);
            }
            Finger::Move => self
                .hands
                .moved(&mut self.table, &self.layout, e.id, q, self.t),
            Finger::Up | Finger::Cancel => self.hands.up(
                &mut self.table,
                &self.layout,
                e.id,
                q,
                self.t,
                e.phase == Finger::Cancel,
            ),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        if !t.is_finite() {
            return;
        }
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.table.update(&self.layout, t, dt);
        self.keep_score();
        // before anyone has touched it, it plays itself, game after game
        if self.round.stage() == Stage::Ready {
            if let Phase::Over { since } = self.table.phase {
                if t - since > 6.5 {
                    self.table.new_game(&self.layout, t);
                    self.told = 0;
                }
            }
        }
        // the phone is felt only once someone plays: playing itself, it stays still in the hand
        let felt = self.table.human.iter().any(|&h| h);
        for c in std::mem::take(&mut self.table.cues) {
            match c {
                _ if !felt => {}
                Cue::Land { .. } | Cue::Strum { .. } => ctx.feel(Haptic::Firm),
                Cue::Capture { .. } => ctx.feel(Haptic::Thud),
                Cue::Knock { hard, .. } if hard > 700.0 => ctx.feel(Haptic::Tick),
                _ => {}
            }
            self.sound.cue(c);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let rows = self.rows();
        self.canvas.render(&ctx.gpu, target, &rows);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.seats.lift_all();
        self.hands.clear(&mut self.table);
    }

    fn save(&self) -> Option<String> {
        let s = Saved {
            record: self.table.game.to_lines(),
            human: self.table.human,
            strength: [
                self.table.strength[0].index(),
                self.table.strength[1].index(),
            ],
            round: self.round.save(),
        };
        serde_json::to_string(&s).ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        let Some(game) = Game::from_lines(&s.record) else {
            return;
        };
        let Some(round) = Match::restored(&s.round) else {
            return;
        };
        self.round = round;
        self.table.game = game;
        self.table.pieces = pieces::Pieces::from_pos(&self.table.game.pos, &self.layout);
        self.table.human = s.human;
        self.table.strength = s.strength.map(Strength::from_index);
        self.table.travel = None;
        self.table.phase = if self.table.game.over() {
            Phase::Over { since: self.t }
        } else {
            Phase::Throw { since: self.t }
        };
        self.told = self.table.turn();
        self.table.relay(&self.layout);
        // the strips as the record left them, each end's player sitting or gone
        let pitch = self.layout.pitch();
        for p in 0..2 {
            let sl = &mut self.table.seals;
            sl.roll[p] = self.table.game.pos.home[p] as f64 * pitch;
            sl.tag[p] = if self.table.human[p] { 0.0 } else { 1.0 };
        }
        self.hands.clear(&mut self.table);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let l = &self.layout;
        let mut out = vec![
            ("dice".to_string(), l.screen(l.dice_rest(self.table.turn()))),
            ("near".to_string(), l.screen(l.dice_rest(0))),
            ("far".to_string(), l.screen(l.dice_rest(1))),
            ("token".to_string(), l.screen(l.token(1))),
            ("board".to_string(), l.screen(l.mid)),
        ];
        // with nothing to move, both name the near side's waiting pieces (a touch there is turned away)
        let (p, to) = self.movable().unwrap_or_else(|| {
            let w = l.screen(l.waiting(0, 0));
            (w, w)
        });
        out.push(("piece".to_string(), p));
        out.push(("target".to_string(), to));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let l = &self.layout;
        let from = l.screen(l.dice_rest(0));
        let to = l.screen([l.dice_rest(0)[0] + l.s * 0.5, l.dice_rest(0)[1] + l.s * 0.9]);
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::drag(0.5, 0.35, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(words::RULES))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the cylinder seals of Ur's royal cemetery, about 2600 BC",
            maker: "excavated by Leonard Woolley",
            place: "Ur",
            year: 1928,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let r = self.table.game.rules;
        toy_kit::switches::Switch::all(&words::SWITCHES, &[r.again, r.safe, r.exact])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let mut r = self.table.game.rules;
        match i {
            0 => r.again = on,
            1 => r.safe = on,
            2 => r.exact = on,
            _ => return,
        }
        self.table.game.set_rules(r);
    }
}

impl Ur {
    /// The table's clocks moved by `by` seconds (it was played ahead in `new` on a clock of its own).
    fn shift_clock(&mut self, by: f64) {
        let shift = |x: &mut f64| *x += by;
        match &mut self.table.phase {
            Phase::Throw { since }
            | Phase::Toss { since, .. }
            | Phase::Read { since, .. }
            | Phase::Passing { since, .. }
            | Phase::Carry { since, .. }
            | Phase::Over { since } => shift(since),
            _ => {}
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    record: String,
    human: [bool; 2],
    strength: [usize; 2],
    round: String,
}

toy_kit::ios_shell!(Ur);
