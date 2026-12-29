//! The toy: fingers to the table (`table.rs`), the table to the stand and the camera, the sound, the
//! match (`toy_kit::rounds`), the words, the museum, the switches, the save.

use crate::camera::Camera;
use crate::cut::Stand;
use crate::game::{Color, Game, Move, Rules};
use crate::layout::{Layout, Thing};
use crate::scene::Shot;
use crate::sound::Sound;
use crate::table::{Event, Held, Side, Stage, Table, AHEAD};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Exhibit, Rules as Words, Stroke, Style};
use toy_kit::rounds::{self, Match, Outcome, Play};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// The rules a reader can switch off.
pub const SWITCHES: [&str; 3] = ["Ko waits a move", "No suicide", "Komi for White"];

/// The computer's game opens on these, so its card shows a game under way.
const OPENING: [&str; 6] = ["E5", "C4", "G6", "C6", "F3", "D7"];

/// A finger moving less than this (points) is still a tap; past it, the stone rides ahead of the finger.
const TAP_PT: f64 = 12.0;

fn match_rules() -> rounds::Rules {
    rounds::Rules {
        players: 2,
        play: Play::Turns,
        first_to: 1,
        countdown: 0.0,
        point_pause: 1.0,
        won_pause: 1.5,
    }
}

pub struct Go {
    table: Table,
    camera: Camera,
    stand: Stand,
    sound: Sound,
    play: Match,
    ppp: f64,
    t: f64,
    steady: bool,
    night: bool,
    laid: Option<i64>,
    /// The demo's own game ended this long ago (it starts another).
    demo_over: f64,
    events: Vec<Event>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    lines: usize,
    moves: String,
    sides: [Side; 2],
    ko: bool,
    no_suicide: bool,
    komi: bool,
    demo: bool,
    play: String,
}

impl Go {
    fn layout(ctx: &Ctx, lines: usize) -> Layout {
        Layout::new(
            [ctx.width as f64 / ctx.ppp, ctx.height as f64 / ctx.ppp],
            lines,
        )
    }

    /// A touch that begins a game: the person is Black, the computer White (as it was set).
    fn begin(&mut self) {
        self.table.demo = false;
        let white = match self.table.sides[1] {
            Side::Engine(l) => Side::Engine(l),
            Side::Person => Side::Engine(1),
        };
        self.table.sides = [Side::Person, white];
        let lines = self.table.game.size();
        self.table.new_game(lines);
        self.events.push(Event::Begin);
    }

    fn feel(ctx: &mut Ctx, events: &[Event]) {
        let mut best: Option<Haptic> = None;
        for e in events {
            let h = match e {
                Event::Click { hard, .. } if *hard > 0.7 => Haptic::Firm,
                Event::Click { .. } | Event::Fill { .. } | Event::Tally { .. } => Haptic::Tick,
                Event::Result(_) => Haptic::Soft,
                Event::Slide => Haptic::Soft,
                _ => continue,
            };
            if best.is_none_or(|b| (h as u8) > (b as u8)) {
                best = Some(h);
            }
        }
        if let Some(h) = best {
            ctx.feel(h);
        }
    }

    /// A finger down at `p` (points).
    fn down(&mut self, e: &PointerEvent) {
        let p = [e.x, e.y];
        if self.table.demo {
            self.play.touch(e.t);
            self.begin();
        } else if matches!(
            self.play.stage(),
            rounds::Stage::Won { .. } | rounds::Stage::Ready
        ) {
            let was_won = matches!(self.play.stage(), rounds::Stage::Won { .. });
            self.play.touch(e.t);
            if self.play.playing() {
                if was_won {
                    let lines = self.table.game.size();
                    self.table.new_game(lines);
                    self.events.push(Event::Begin);
                }
            } else {
                return;
            }
        }
        if let Some((seat, thing)) = self.table.at.thing_at(p) {
            if let Thing::Size(_) = thing {
                if self.table.game.moves.len() > 3 && matches!(self.table.stage, Stage::Play) {
                    self.table.events.push(Event::Rattle { seat: 0 });
                    return;
                }
            }
            self.table.touch_thing(seat, thing);
            return;
        }
        let Some((x, y)) = self.table.at.nearest(p) else {
            return;
        };
        match self.table.stage {
            Stage::Play => {}
            Stage::Agree { .. } => {
                if !self.table.empty_at(x, y) {
                    self.table.toggle_dead(x, y);
                    return;
                }
                self.table.resume();
            }
            Stage::Count { .. } => return,
        }
        if self.table.held.is_none() {
            let white = self.table.to_play() == Color::White;
            self.table.held = Some(Held {
                id: e.id,
                white,
                at: p,
                over: Some((x, y)),
                down_t: e.t,
                travelled: 0.0,
            });
            self.table.events.push(Event::Rattle {
                seat: usize::from(white),
            });
        }
    }

    fn moved(&mut self, e: &PointerEvent) {
        let at = self.table.at.clone();
        let Some(h) = self.table.held.as_mut().filter(|h| h.id == e.id) else {
            return;
        };
        let p = [e.x, e.y];
        h.travelled = h.travelled.max((p[0] - h.at[0]).hypot(p[1] - h.at[1]));
        let up = at.seats[usize::from(h.white)].up;
        let aim = if h.travelled > TAP_PT {
            [p[0] + up[0] * AHEAD, p[1] + up[1] * AHEAD]
        } else {
            p
        };
        h.over = at.nearest(aim);
        if h.travelled <= TAP_PT {
            return;
        }
        h.at = p;
    }

    fn up(&mut self, e: &PointerEvent, cancel: bool) {
        let Some(h) = self.table.held.filter(|h| h.id == e.id) else {
            return;
        };
        self.table.held = None;
        // a quick, firm placing is the loud click; a slow one slid into place is quiet
        let held = (e.t - h.down_t).max(0.0);
        let hard = (1.0 - (held as f32 - 0.12).max(0.0) * 1.4).clamp(0.2, 1.0);
        let placed = !cancel && h.over.is_some_and(|(x, y)| self.table.drop_at(x, y, hard));
        if !placed {
            let seat = usize::from(h.white);
            let from = h.over.map_or(h.at, |(x, y)| self.table.at.point(x, y));
            let to = self.table.at.seats[seat].bowl;
            self.table.flights.push(crate::table::Flight {
                from,
                to,
                white: h.white,
                t: 0.0,
                dur: 0.4,
                lid: None,
            });
            if cancel {
                self.table.events.push(Event::Slide);
            }
        }
    }

    fn keep_match(&mut self) {
        // the match's turn follows the game's
        if self.play.playing() {
            let s = self.table.to_play().index();
            if self.play.turn() != Some(s) {
                self.play.pass();
            }
        }
        for e in &self.events {
            if let Event::Result(w) = e {
                if self.play.playing() {
                    self.play.point(match w {
                        Some(s) => Outcome::Seat(*s),
                        None => Outcome::Draw,
                    });
                }
            }
        }
        self.play.take_events();
    }
}

impl Toy for Go {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        crate::engine::policy::ready();
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let at = Self::layout(ctx, 9);
        let mut table = Table::new(at, 0x1623_0613);
        // a few moves already on the board before the first frame, so the card opens on a game (laid from
        // a line, not thought: thinking is for the frames)
        for line in OPENING {
            if let Some(m) = Move::parse(line, 9) {
                table.play(m, 0.5);
            }
        }
        table.events.clear();
        table.flights.clear();
        // the computer's hand is already on its way to the bowl in the first frame
        table.wait = 0.0;
        Ok(Go {
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            stand: Stand::new(ctx.ppp as f32),
            sound: Sound::default(),
            play: Match::new(match_rules()),
            table,
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            night: ctx.night,
            laid: None,
            demo_over: 0.0,
            events: Vec::with_capacity(32),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.table.at = Self::layout(ctx, self.table.game.size());
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.table.held = None;
        self.table.flights.clear();
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
        self.night = ctx.night;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => self.down(&e),
            Phase::Move => self.moved(&e),
            Phase::Up => self.up(&e, false),
            Phase::Cancel => self.up(&e, true),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        if t.is_finite() {
            self.play.update(t);
        }
        self.table.step(dt);
        self.events.append(&mut self.table.events);
        Self::feel(ctx, &self.events);
        self.sound.tell(&self.events);
        self.keep_match();
        self.events.clear();
        // the demo plays itself game after game
        if self.table.demo && self.table.result().is_some() {
            self.demo_over += dt;
            if self.demo_over > 5.0 {
                self.demo_over = 0.0;
                self.table.new_game(self.table.game.size());
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(d) = self.camera.due(&ctx.gpu, target, self.t) else {
            return;
        };
        // on twos, or on ones while a stone is carried
        let busy = self.table.held.is_some() || self.table.arms.iter().any(|a| !a.away());
        let lay = busy || self.laid.is_none_or(|l| d / 2 != l / 2);
        if lay {
            let shot = Shot {
                table: &self.table,
                ppp: ctx.ppp as f32,
                drawing: d,
            };
            shot.lay(&mut self.stand);
            self.camera.load(&ctx.gpu, &self.stand);
            self.laid = Some(d);
        }
        self.camera
            .expose(&ctx.gpu, target, d, self.steady, self.night);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let r = self.table.game.rules;
        serde_json::to_string(&Saved {
            lines: self.table.game.size(),
            moves: self.table.game.line(),
            sides: self.table.sides,
            ko: r.ko,
            no_suicide: r.no_suicide,
            komi: self.table.komi,
            demo: self.table.demo,
            play: self.play.save(),
        })
        .ok()
    }

    fn restore(&mut self, ctx: &mut Ctx, saved: &str) {
        let Ok(s) = serde_json::from_str::<Saved>(saved) else {
            return;
        };
        if ![9, 13, 19].contains(&s.lines) || s.moves.len() > 8 * crate::game::MOST_MOVES {
            return;
        }
        let rules = Rules {
            ko: s.ko,
            no_suicide: s.no_suicide,
        };
        let Some(game) = Game::from_moves_line(s.lines, rules, &s.moves) else {
            return;
        };
        let sides = s.sides.map(|x| match x {
            Side::Engine(l) => Side::Engine(l.min(2)),
            p => p,
        });
        self.table.at = Self::layout(ctx, s.lines);
        self.table.new_game(s.lines);
        self.table.game = game;
        self.table.sides = sides;
        self.table.komi = s.komi;
        self.table.demo = s.demo;
        if let Some(m) = Match::restored(&s.play) {
            self.play = m;
        }
        if self.table.game.phase() == crate::game::Phase::Stopped {
            // a stopped game comes back to its agreement
            self.table.stop();
        }
        self.laid = None;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let at = &self.table.at;
        let mut v = vec![
            ("board".to_string(), at.centre),
            ("black bowl".to_string(), at.seats[0].bowl),
            ("white bowl".to_string(), at.seats[1].bowl),
            ("black lid".to_string(), at.seats[0].lid),
            ("white lid".to_string(), at.seats[1].lid),
            ("black incense".to_string(), at.seats[0].incense),
            ("white incense".to_string(), at.seats[1].incense),
            ("size 9".to_string(), at.sizes[0]),
            ("size 13".to_string(), at.sizes[1]),
            ("size 19".to_string(), at.sizes[2]),
        ];
        let n = at.lines;
        for x in 0..n {
            for y in 0..n {
                v.push((Move::Play(x as u8, y as u8).to_line(), at.point(x, y)));
            }
        }
        v
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let at = &self.table.at;
        let n = at.lines;
        let p = at.point(n / 2 - 2, n / 2 - 1);
        Some(Demo::new(
            "Tap a point to set your stone. Tap their lid to pass.",
            vec![Stroke::tap(0.6, p), Stroke::tap(3.2, at.seats[1].lid)],
        ))
    }

    fn rules(&self) -> Option<Words> {
        Some(Words::lines(&[
            "Go by the Nihon Ki-in's rules: take turns to set a stone; a chain with no empty point beside it is taken.",
            "To pass, tap the other player's lid. After two passes, tap any stones you call dead; then territory and prisoners are counted, White adding 6.5.",
            "Lit incense: the computer plays that side, one stick per step of strength. Tap it until it goes out to play that side yourself.",
            "The small boards choose 9, 13 or 19 lines. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Tako no hone's kirigami",
            maker: "Yasuji Murata",
            place: "Yokohama Cinema Shōkai",
            year: 1927,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        crate::toy_museum::exhibits()
    }

    fn switches(&self) -> Vec<Switch> {
        let r = self.table.game.rules;
        Switch::all(&SWITCHES, &[r.ko, r.no_suicide, self.table.komi])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let mut r = self.table.game.rules;
        match i {
            0 => r.ko = on,
            1 => r.no_suicide = on,
            2 => self.table.komi = on,
            _ => return,
        }
        self.table.game.set_rules(r);
        self.table.engine.forget();
        self.laid = None;
    }
}
