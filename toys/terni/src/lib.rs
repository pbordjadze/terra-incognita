//! Three in a row (a working title): noughts and crosses and its Roman cousin, the three-pebble game, on a
//! board scratched into the steps of the Basilica Julia in the Roman Forum, where idlers cut their game
//! boards into the marble. Two seats face each other across the board (`contest.rs`); before anyone
//! touches, two little scratched players play each other there, and a touch takes a seat. The toy plays any
//! seat no one holds, perfectly at its strongest, like a child at its weakest (`solve.rs`). Rounds are
//! first to three (`rounds::Match`); the score is Roman tallies cut beside each little player, growing as it wins.
//!
//! The switches are the variants: the moving game (three pebbles each, laid and then slid: three men's
//! morris), the wheel (the circle with spokes found in the Forum's pavements) and misère.
//!
//! It is drawn as Francesco and Fernando Cerchio made *Notturno n. 2* (Turin, 1935): the setting one pencil
//! drawing on paper for the scene (`scene.rs`), the moving things drawn again on a sheet of tracing paper
//! laid over it for every picture (`overlay.rs`), photographed on 16 mm (`camera.wgsl`). The sound is the
//! stone's own in the Forum's open air (`sound.rs`).

pub mod contest;
pub mod figure;
pub mod overlay;
pub mod pencil;
pub mod rules;
pub mod scene;
pub mod solve;
pub mod sound;

use contest::{Contest, Happen};
use overlay::Marks;
use pencil::{Pencil, Rng, Sheet};
use rules::{Board, Move, Variant};
use scene::Layout;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Basilica Julia, Forum Romanum, Rome (lon, lat).
pub const PLACE: (f64, f64) = (12.4847, 41.8919);

/// Drawings a second (on twos, as a small amateur crew drew them), and the film's frames.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;

/// The switches: rules that are on until the reader turns them off.
pub const RULES: [&str; 3] = ["Place, never slide", "Square board", "Three in a row wins"];

/// A finger at the board: where it came down, and whether it has taken up a pebble.
#[derive(Clone, Copy, Debug)]
struct Press {
    id: u64,
    from: [f64; 2],
    moved: bool,
    on_board: bool,
}

pub struct Terni {
    contest: Contest,
    layout: Layout,
    marks: Marks,
    sound: sound::Sound,
    on: [bool; 3],
    press: Option<Press>,
    /// a pebble a person has taken up by a tap, waiting for a tap on where it goes
    chosen: Option<u8>,
    painter: Painter,
    ground: Layer,
    sheet: Layer,
    camera: Backdrop,
    ground_drawn: bool,
    drawn: Option<i64>,
    drawing: i64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Terni {
    fn variant(&self) -> Variant {
        Variant {
            moving: !self.on[0],
            board: if self.on[1] {
                Board::Square
            } else {
                Board::Wheel
            },
            misere: !self.on[2],
        }
    }

    fn relayout(&mut self) {
        let size = [self.size[0] as f64, self.size[1] as f64];
        self.layout = Layout::new(size, self.ppp, self.contest.variant());
        self.ground_drawn = false;
        self.drawn = None;
    }

    fn px(&self, e: &PointerEvent) -> [f64; 2] {
        [e.x * self.ppp, e.y * self.ppp]
    }

    /// What happened at the board: the picture's timings and the sound.
    fn heard(&mut self) {
        let t = self.t;
        for h in std::mem::take(&mut self.contest.out) {
            match h {
                Happen::Laid { at, seat } | Happen::Slid { to: at, seat, .. } => {
                    self.marks.laid[at as usize] = t;
                    if !self.contest.humans[seat.min(1)] {
                        self.marks.by_toy = Some((seat, at, t));
                    }
                }
                Happen::Ended { line, to } => {
                    self.marks.ended = Some((t, line, to));
                    if let (Some(w), toy_kit::rounds::Stage::Ready) = (to, self.contest.m.stage()) {
                        if let Some(n) = self.marks.demo_score.get_mut(w) {
                            *n += 1;
                            self.marks.scored[w] = t;
                        }
                    }
                }
                Happen::Wiped => {
                    self.marks.ended = None;
                    self.marks.held = None;
                    self.chosen = None;
                    self.marks.wiped = t;
                    let first = self.contest.m.rules().first_to;
                    if self.marks.demo_score.iter().any(|&n| n >= first) {
                        self.marks.demo_score = [0; 2];
                    }
                }
                Happen::Round(toy_kit::rounds::Event::Point(toy_kit::rounds::Outcome::Seat(s))) => {
                    if let Some(at) = self.marks.scored.get_mut(s) {
                        *at = t;
                    }
                }
                Happen::Sat(s) => {
                    self.marks.sat[s] = t;
                    self.marks.demo_score = [0; 2];
                }
                _ => {}
            }
            self.sound.happen(&h, &self.contest, &self.layout);
        }
    }

    fn board_down(&mut self, p: [f64; 2]) {
        if !self.contest.persons_turn() || self.contest.game.placing() {
            return;
        }
        let g = &self.contest.game;
        if let Some(i) = self.layout.point_at(p) {
            if g.cells[i as usize] == g.to_move && !g.slides_from(i).is_empty() {
                self.marks.held = Some((i, self.layout.pts[i as usize]));
                self.chosen = None;
                self.contest.out.push(Happen::Lifted(i));
            }
        }
    }

    fn board_up(&mut self, pr: Press, p: [f64; 2]) {
        if !self.contest.persons_turn() {
            self.marks.held = None;
            return;
        }
        let at = self.layout.point_at(p);
        if self.contest.game.placing() {
            match at {
                Some(i) => {
                    self.contest.person(Move::Place(i), self.t);
                }
                None if pr.on_board => self.contest.out.push(Happen::Refused),
                None => {}
            }
            return;
        }
        if let Some((from, _)) = self.marks.held.take() {
            match at {
                Some(to) if to != from && self.contest.game.legal(Move::Slide(from, to)) => {
                    self.contest.person(Move::Slide(from, to), self.t);
                }
                // a tap on a pebble chooses it; the next tap says where
                Some(to) if to == from && !pr.moved => self.chosen = Some(from),
                _ => self.contest.out.push(Happen::Lifted(from)),
            }
            return;
        }
        if let (Some(from), Some(to)) = (self.chosen, at) {
            if self.contest.game.legal(Move::Slide(from, to)) {
                self.contest.person(Move::Slide(from, to), self.t);
                self.chosen = None;
                return;
            }
        }
        self.chosen = None;
        if pr.on_board {
            self.contest.out.push(Happen::Refused);
        }
    }

    fn draw_ground(&mut self, ctx: &mut Ctx) {
        let mut p = Pencil::new(&mut self.painter, Sheet::Ground, self.ppp, 1935);
        scene::ground(&mut p, &self.layout, 31);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.ground.view,
            self.ground.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.ground_drawn = true;
    }

    /// The tracing sheet for drawing number `d`, laid over the ground.
    fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let seed = if self.still { 7 } else { d as u64 };
        let mut r = Rng::new(seed ^ 0x0C1A);
        // laid by hand on the ground drawing: never quite where the last one lay
        let k = if self.still { 0.0 } else { 1.0 };
        let shift = [
            r.signed() * 0.9 * self.ppp * k,
            r.signed() * 0.7 * self.ppp * k,
        ];
        let mut p = Pencil::new(&mut self.painter, Sheet::Tracing, self.ppp, seed);
        p.shift = shift;
        p.hand = 1.0;
        let mut marks = self.marks.clone();
        if let (Some(c), None) = (self.chosen, marks.held) {
            marks.held = Some((c, self.layout.pts[c as usize]));
        }
        overlay::draw(&mut p, &self.contest, &self.layout, &marks, self.t);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.sheet.clear(&mut enc);
        self.ground.composite(&mut enc, &self.sheet.view);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// A point's place in points (for plans and the demo).
    fn pt(&self, i: u8) -> [f64; 2] {
        let q = self.layout.pts[i as usize];
        [q[0] / self.ppp, q[1] / self.ppp]
    }
}

/// The museum card (`Toy::museum`), and where each label comes from.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Notturno n. 2",
            "Francesco and Fernando Cerchio, Turin, 1935",
            "One pencil drawing for the setting, and the moving parts drawn on sheets of tracing paper laid over it.",
        )
        .see(
            "Read about it",
            "https://www.animata.beniculturali.unipd.it/wp-content/uploads/2015/04/Cabiria-178-Scrimitore.pdf",
        )
        .at(7.686, 45.070),
        Exhibit::sound(
            "Hearing the Forum",
            "Susanne Muth, Stefan Weinzierl and team, Berlin",
            "They rebuilt the Forum's sound in a computer to ask how far a speech carried. Here: stone on marble, and that square's echo.",
        )
        .see(
            "Read about it",
            "https://www.berlin-university-alliance.de/en/impressions/20180711-forum-romanum/index.html",
        )
        .here(),
        Exhibit::real(
            "Encore sur la « marelle ronde »",
            "Ulrich Schädler, Kentron 34, 2018",
            "Ovid wrote of three stones each, a line to win. The wheel as a three-stone board is a guess of about 1900.",
        )
        .see("Read the article", "https://journals.openedition.org/kentron/2666")
        .here(),
        Exhibit::place(
            "The Basilica Julia, Roman Forum",
            "On the Forum's south side, by the Temple of Castor and Pollux",
            "Look down at its steps: the boards idlers scratched are still there.",
        )
        .see("Read about it", "https://www.museionline.info/roma-musei-e-monumenti/basilica-giulia"),
    ]
}

impl Toy for Terni {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.contest.warm() && self.camera.ready()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ground = Layer::new(&ctx.gpu, size);
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "terni camera", CAMERA, &sheet.view);
        let mut contest = Contest::new(Variant::default(), 0x7E41);
        // it opens mid-game: the little players already a few moves in
        let mut t = 0.0;
        while t < 2.6 {
            t += 0.05;
            contest.update(t - 2.6);
        }
        contest.out.clear();
        let layout = Layout::new([size[0] as f64, size[1] as f64], ctx.ppp, contest.variant());
        Ok(Terni {
            contest,
            layout,
            marks: Marks {
                laid: [-10.0; 9],
                wiped: -10.0,
                sat: [-10.0; 2],
                scored: [-10.0; 2],
                ..Marks::default()
            },
            sound: sound::Sound::default(),
            on: [true; 3],
            press: None,
            chosen: None,
            painter: Painter::new(&ctx.gpu),
            ground,
            sheet,
            camera,
            ground_drawn: false,
            drawn: None,
            drawing: 0,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.ground = Layer::new(&ctx.gpu, self.size);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "terni camera", CAMERA, &self.sheet.view);
        self.relayout();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.px(&e);
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        let seat = self.layout.seats.finger(&e);
        match e.phase {
            Phase::Down => {
                let on_board = self.layout.on_board(p);
                let play = self.contest.touch(e.t, seat, on_board);
                if play && self.press.is_none() {
                    self.press = Some(Press {
                        id: e.id,
                        from: p,
                        moved: false,
                        on_board,
                    });
                    self.board_down(p);
                }
                ctx.haptic();
            }
            Phase::Move => {
                if let Some(pr) = self.press.as_mut().filter(|pr| pr.id == e.id) {
                    if (p[0] - pr.from[0]).hypot(p[1] - pr.from[1]) > 8.0 * self.ppp {
                        pr.moved = true;
                    }
                    if let Some(h) = self.marks.held.as_mut() {
                        h.1 = p;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(pr) = self.press.filter(|pr| pr.id == e.id) {
                    self.press = None;
                    if e.phase == Phase::Up {
                        self.board_up(pr, p);
                    } else {
                        self.marks.held = None;
                    }
                }
            }
        }
        self.heard();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        let v = self.variant();
        if v != self.contest.variant() {
            self.contest.set_variant(v, t);
            self.relayout();
        }
        self.contest.update(t);
        if !self.contest.persons_turn() {
            self.marks.held = None;
            self.chosen = None;
        }
        self.heard();
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.ground_drawn {
            self.draw_ground(ctx);
            self.drawn = None;
        }
        // a pebble in a finger is drawn where the finger is, at once
        let d = self.drawing;
        if self.drawn != Some(d) || self.marks.held.is_some() {
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let e = (self.t * FRAMES).floor();
        let mut f = Rng::new(e as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let flicker = 1.0 + 0.03 * f.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                3.1,
                0.0,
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
        Some(self.contest.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(mut c) = Contest::restored(saved, self.t) {
            // the switches are the reader's now, not the save's
            c.set_variant(self.variant(), self.t);
            c.out.clear();
            self.contest = c;
            self.relayout();
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out: Vec<(String, [f64; 2])> =
            (0..9u8).map(|i| (format!("p{i}"), self.pt(i))).collect();
        for s in 0..2 {
            let (o, _, _) = self.layout.player(s, 0.0);
            out.push((format!("seat{s}"), [o[0] / self.ppp, o[1] / self.ppp]));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (o, _, _) = self.layout.player(0, 0.0);
        let seat = [o[0] / self.ppp, o[1] / self.ppp];
        let v = self.variant();
        let what = if v.board == Board::Square && !v.moving {
            "Three in a row on a Roman step. Tap your side, then a square."
        } else {
            "Three in a row on a Roman step. Tap your side, then a spot."
        };
        Some(info::Demo::new(
            what,
            vec![
                info::Stroke::tap(0.4, seat),
                info::Stroke::tap(2.2, self.pt(4)),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Idlers cut game boards into the steps of the Basilica Julia, in the Roman Forum. Some are still there.",
            "What did the Romans call this one? No one knows. Ovid wrote of a small board, three stones each, a line to win.",
            "Tap your side to sit; the toy plays any side left empty. First to three rounds. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Notturno n. 2",
            maker: "Francesco and Fernando Cerchio",
            place: "Turin",
            year: 1935,
        })
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Terni);
