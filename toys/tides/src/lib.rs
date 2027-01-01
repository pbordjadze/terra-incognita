//! Tides (a working title): the bay of Mont-Saint-Michel at the spring tide, from Genêts to the Mount. The tide
//! comes in over the flats at about a walker's pace, filling the river channels first (deeper water runs
//! faster: over 2 m/s in a channel, about 0.6 on the sand); where a channel has just moved, the sand it left
//! stays soaked underneath and takes a walker's feet. A finger leads a guide, and a party of walkers follows
//! in the guide's footprints; bring them to the Mount before the sea closes round it (`game.rs`). The moon
//! sets each tide's size, keeping its real month from today; drag it and the tides change.
//!
//! Friends on their own phones each lead a party on the same tide (`wire.rs`); alone, the bay's own guide
//! crosses beside you.
//!
//! Painted as Florence Miailhe paints her films (*Hammam*, 1991, in animated dry pastel; *La Traversée*,
//! 2021, in oil on glass): on glass lit from below, under a camera, each image wiped in part and painted
//! over, so each keeps the traces of the ones before (`glass.rs`).

pub mod bay;
pub mod game;
pub mod glass;
mod museum;
pub mod party;
pub mod sound;
pub mod tide;
pub mod view;
pub mod wire;

use bay::{Bay, MOUNT};
use game::{island_foot, Events, Game};
use glass::{Dab, Figure, Glass, Scene};
use party::{Party, State};
use sound::Sound;
use toy_kit::switches::Switch;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: Genêts, on the bay's north shore (lon, lat).
pub const PLACE: (f64, f64) = (-1.478, 48.684);
/// Drawings a second (on twos, at 24 frames), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 12.0;
const STILL_HZ: f64 = 4.0;
/// How much of the last drawing each new one wipes (the rest shows through, fading).
const WIPE: f32 = 0.42;
/// One screen's width of drag moves the moon this much of its month.
const MOON_DRAG: f64 = 0.5;

/// Each seat's scarves: madder, ultramarine, yellow ochre, viridian (then round again); the bay's own walkers
/// in undyed wool.
const COLOURS: [[f32; 3]; 4] = [
    [0.74, 0.2, 0.14],
    [0.18, 0.28, 0.66],
    [0.86, 0.62, 0.16],
    [0.12, 0.48, 0.38],
];
const BAYS_OWN: [f32; 3] = [0.88, 0.85, 0.76];

enum Grip {
    Lead,
    Moon { x0: f64, age0: f64 },
}

struct Finger {
    id: u64,
    grip: Grip,
}

pub struct Tides {
    game: Game,
    glass: Glass,
    view: View,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    drawn: Option<i64>,
    /// A finger came down to lead: paint the plate this frame.
    poke: bool,
    motion: bool,
    /// the sea's moving edge, smoothed (cells a second), for the sound
    filling: f32,
    /// walkers pulled out so far (the phrase their notes walk)
    freed: u32,
}

fn colour(seat: u8) -> [f32; 3] {
    COLOURS[seat as usize % COLOURS.len()]
}

/// Where the `i`th walker of a party stands once across: up on the rocks at the Mount's foot, in a loose row.
fn on_rocks(foot: [f32; 2], i: usize) -> [f32; 2] {
    [
        foot[0] + (i as f32 - 2.5) * 0.02,
        foot[1] + (i % 2) as f32 * 0.014,
    ]
}

/// A walker who has come across, standing on the rocks.
fn standing(at: [f32; 2], colour: [f32; 3], alpha: f32) -> Figure {
    Figure {
        at,
        was: at,
        guide: false,
        colour,
        stride: 0.0,
        sunk: 0.0,
        depth: 0.0,
        stuck: false,
        alpha,
        west: false,
    }
}

fn figures_of(
    out: &mut Vec<Figure>,
    bay: &Bay,
    p: &Party,
    (colour, foot): ([f32; 3], [f32; 2]),
    alpha: f32,
) {
    let fade = alpha * (1.0 - p.leaving.unwrap_or(0.0));
    let (depth, _) = bay.at(p.guide);
    out.push(Figure {
        at: p.guide,
        was: p.guide_was,
        guide: true,
        colour,
        stride: if p.moving { p.stride } else { 0.0 },
        sunk: 0.0,
        depth,
        stuck: false,
        alpha: fade,
        west: p.west,
    });
    for (i, w) in p.walkers.iter().enumerate() {
        let (a, sunk, stuck) = match w.state {
            State::Walking => (1.0, 0.0, false),
            State::Stuck(s, _) => (1.0, s, true),
            State::Back(f) => (1.0 - f, 0.0, false),
            State::Across => {
                out.push(standing(on_rocks(foot, i), colour, fade));
                continue;
            }
            State::Gone => continue,
        };
        let (depth, _) = bay.at(w.at);
        out.push(Figure {
            at: w.at,
            was: w.was,
            guide: false,
            colour,
            stride: w.stride,
            sunk,
            depth,
            stuck,
            alpha: a * fade,
            west: w.west,
        });
    }
}

/// The dusk that falls at high water, the tide's end (0 to 1), and lifts as the ebb is painted over.
fn dusk(part: tide::Part, t: f32) -> f32 {
    const MOST: f32 = 0.55;
    match part {
        tide::Part::Flood => 0.0,
        tide::Part::High => MOST * (t / 1.5).min(1.0),
        tide::Part::Ebb => MOST * (1.0 - t / tide::EBB_S).max(0.0),
    }
}

impl Tides {
    fn figures(&self) -> Vec<Figure> {
        let g = &self.game;
        let mut out = Vec::new();
        for f in &g.friends {
            let c = colour(f.seat);
            out.push(Figure {
                at: f.shown,
                was: f.was,
                guide: true,
                colour: c,
                stride: f.stride,
                sunk: 0.0,
                depth: g.bay.at(f.shown).0,
                stuck: false,
                alpha: f.here,
                west: f.shown[0] > f.was[0],
            });
            for (i, w) in f.walkers.iter().enumerate() {
                if w.state == 2 {
                    out.push(standing(on_rocks(island_foot(f.seat), i), c, f.here));
                    continue;
                }
                if w.state == 4 {
                    continue;
                }
                let at = w.shown;
                out.push(Figure {
                    at,
                    was: w.was,
                    guide: false,
                    colour: c,
                    stride: f.stride + at[1] * 300.0,
                    sunk: if w.state == 1 { 0.6 } else { 0.0 },
                    depth: g.bay.at(at).0,
                    stuck: w.state == 1,
                    alpha: f.here * if w.state == 3 { 0.5 } else { 1.0 },
                    west: at[0] > w.was[0],
                });
            }
        }
        for (seat, p, _) in &g.left {
            figures_of(
                &mut out,
                &g.bay,
                p,
                (colour(*seat), island_foot(*seat)),
                1.0,
            );
        }
        if let Some(own) = &g.own {
            let foot = [MOUNT[0] + 0.2, MOUNT[1] - bay::MOUNT_R * 0.8];
            figures_of(&mut out, &g.bay, own, (BAYS_OWN, foot), 1.0);
        }
        figures_of(
            &mut out,
            &g.bay,
            &g.mine,
            (colour(g.seat), island_foot(g.seat)),
            1.0,
        );
        // the far ones first, so the near stand over them
        out.sort_by(|a, b| b.at[1].total_cmp(&a.at[1]));
        out
    }

    fn dabs(&self) -> Vec<Dab> {
        self.game
            .marks
            .iter()
            .map(|m| Dab {
                at: m.at,
                colour: colour(m.seat),
                kind: m.kind,
                f: m.t / m.life(),
            })
            .collect()
    }

    fn prints(&self) -> Vec<([f32; 2], f32)> {
        let g = &self.game;
        let mut out = Vec::new();
        for p in std::iter::once(&g.mine)
            .chain(g.own.as_ref())
            .chain(g.left.iter().map(|l| &l.1))
        {
            let n = p.prints.len().max(1) as f32;
            for (i, at) in p.prints.iter().enumerate() {
                if g.bay.at(*at).0 < 0.04 {
                    out.push((*at, (i as f32 + 1.0) / n));
                }
            }
        }
        out
    }

    fn heard(&mut self, ctx: &mut Ctx, ev: &Events, dt: f32) {
        self.sound.steps(ev.steps, ev.splashes);
        for _ in 0..ev.across.min(4) {
            self.sound.bell(0.0);
        }
        if ev.stuck > 0 {
            self.sound.gulp();
            ctx.haptic();
        }
        if ev.freed > 0 {
            // each pulled out a short note, the next up a little phrase, so a file freed one by one is a tune
            self.freed = self.freed.wrapping_add(1);
            let phrase = [0.45, 0.55, 0.65, 0.75, 0.62, 0.85];
            self.sound.short(phrase[self.freed as usize % phrase.len()]);
        }
        if let Some(high) = ev.friend_led {
            self.sound.note(high, true);
        }
        // a friend's walker taken by the sand, or pulled out, is heard too, a little quieter
        if ev.friend_stuck > 0 {
            self.sound.gulp();
        }
        if ev.friend_freed > 0 {
            self.sound.note(0.6, true);
        }
        if ev.came > 0 {
            self.sound.bell(7.0);
            self.sound.bell(12.0);
        }
        if ev.went > 0 {
            self.sound.bell(-5.0);
        }
        if ev.island {
            for _ in 0..3 {
                self.sound.bell(-12.0);
            }
        }
        // high water, the tide's end: a peal, a bell for each walker brought across
        if ev.high {
            for _ in 0..self.game.round_across.min(6) {
                self.sound.bell(5.0);
            }
        }
        let rate = self.game.bay.filled as f32 / dt.max(1e-3);
        self.filling += (rate - self.filling) * (dt * 2.0).min(1.0);
        let sea =
            (self.filling / 40.0).min(1.0) * 0.8 + 0.2 * (self.game.tau - 0.3).clamp(0.0, 1.0);
        self.sound.set(sea, 0.55);
    }

    fn named(&self, name: &str) -> [f64; 2] {
        self.anchors()
            .into_iter()
            .find(|a| a.0 == name)
            .map(|a| a.1)
            .unwrap_or([200.0, 500.0])
    }

    fn pt(&self, p: [f32; 2]) -> [f64; 2] {
        let (px, _) = self.view.px(p);
        let k = self.view.ppp as f64;
        [px[0] as f64 / k, px[1] as f64 / k]
    }

    /// Where the walk meets the Sée's channel this tide.
    fn ford(&self) -> [f32; 2] {
        let b = &self.game.bay;
        for j in 0..bay::NV {
            let p = [0.1, bay::V0 + (j as f32 + 0.5) * bay::dv()];
            if let Some(c) = bay::cell(p) {
                if b.river[c] > 0.2 && p[1] > 1.0 {
                    return p;
                }
            }
        }
        [0.1, 2.2]
    }
}

impl Toy for Tides {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // to the hour: the tide's range doesn't move in an hour, and a toy opened twice the
        // same hour plays the same
        let age = (tide::moon_age(toy_kit::wall_clock()) * 24.0).floor() / 24.0;
        Ok(Tides {
            game: Game::new(age, 1),
            glass: Glass::new(ctx),
            view: View::new(ctx.width, ctx.height, ctx.ppp),
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            drawn: None,
            poke: false,
            motion: !ctx.reduce_motion,
            filling: 0.0,
            freed: 0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.glass.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = View::new(ctx.width, ctx.height, ctx.ppp);
        self.glass.resize(ctx);
        self.fingers.clear();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let k = self.view.ppp as f64;
        let px = [(e.x * k) as f32, (e.y * k) as f32];
        if !(px[0].is_finite() && px[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 4 {
                    return;
                }
                let (mc, mr) = self.view.moon();
                let on_moon = (px[0] - mc[0]).hypot(px[1] - mc[1]) < mr * 2.6;
                let grip = if on_moon {
                    Grip::Moon {
                        x0: e.x,
                        age0: self.game.age,
                    }
                } else {
                    let p = self.view.bay(px);
                    self.game.lead(p, true);
                    // the plate painted in this frame, not at the next drawing
                    self.poke = true;
                    self.sound.note(((p[1] - 0.2) / 5.8).clamp(0.0, 1.0), false);
                    Grip::Lead
                };
                if on_moon {
                    self.poke = true;
                    self.sound.note(0.95, false);
                }
                self.fingers.push(Finger { id: e.id, grip });
                ctx.haptic();
            }
            Phase::Move => {
                let Some(f) = self.fingers.iter().find(|f| f.id == e.id) else {
                    return;
                };
                match f.grip {
                    Grip::Lead => {
                        let p = self.view.bay(px);
                        self.game.lead(p, false);
                    }
                    Grip::Moon { x0, age0 } => {
                        let w = (self.view.w as f64 / k).max(1.0);
                        let age = age0 + (e.x - x0) / w * tide::MONTH * MOON_DRAG;
                        self.game.moon(&mut ctx.together, age);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        let ev = self.game.step(&mut ctx.together, dt);
        self.heard(ctx, &ev, dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let hz = if self.motion { DRAWINGS_HZ } else { STILL_HZ };
        let d = (self.t * hz).floor() as i64;
        if self.drawn != Some(d) || self.glass.fresh || self.poke {
            self.poke = false;
            // drawings the plate missed (a frame long away) are wiped as if they had been made
            let missed = self.drawn.map(|p| (d - p).clamp(1, 12)).unwrap_or(12) as i32;
            self.drawn = Some(d);
            self.glass.upload(&ctx.gpu, &self.game.bay);
            let g = &self.game;
            let ebb = g.part == tide::Part::Ebb;
            let leading = self.fingers.iter().any(|f| matches!(f.grip, Grip::Lead));
            let scene = Scene {
                drawing: d as f32,
                moon: (g.age / tide::MONTH) as f32,
                lights: g.lights().min(60) as f32,
                wipe: 1.0 - (1.0 - if ebb { 0.8 } else { WIPE }).powi(missed)
                    + if missed >= 8 { 1.0 } else { 0.0 },
                sea: g.sea(),
                motion: if self.motion { 1.0 } else { 0.0 },
                aim: g.mine.target.filter(|_| leading),
                moon_held: self
                    .fingers
                    .iter()
                    .any(|f| matches!(f.grip, Grip::Moon { .. })),
                night: dusk(g.part, g.part_t),
            };
            let on = glass::OnTheSand {
                figures: self.figures(),
                prints: self.prints(),
                dabs: self.dabs(),
            };
            self.glass
                .paint(&ctx.gpu, &mut enc, &self.view, &scene, &on);
        }
        let frame = (self.t * 24.0).floor() as f32;
        let m = if self.motion { 1.0 } else { 0.0 };
        self.glass.shoot(
            &ctx.gpu,
            &mut enc,
            target,
            [frame * m, self.drawn.unwrap_or(0) as f32, self.view.ppp, m],
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.3} {}", self.game.age, self.game.across))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace();
        if let Some(Ok(a)) = it.next().map(str::parse::<f64>) {
            if a.is_finite() {
                self.game.age = a.rem_euclid(tide::MONTH);
            }
        }
        if let Some(Ok(n)) = it.next().map(str::parse::<u32>) {
            self.game.across = n.min(100_000);
        }
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("tides", 4))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.view.ppp as f64;
        let (mc, _) = self.view.moon();
        vec![
            ("mount".into(), self.pt([MOUNT[0] - 0.05, MOUNT[1] - 0.12])),
            ("ford".into(), self.pt(self.ford())),
            ("beyond".into(), self.pt([0.0, self.ford()[1] + 0.5])),
            ("sand".into(), self.pt([0.2, 1.2])),
            ("east".into(), self.pt([-0.5, 1.6])),
            ("guide".into(), self.pt(self.game.mine.guide)),
            ("moon".into(), [mc[0] as f64 / k, mc[1] as f64 / k]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let guide = self.named("guide");
        let ford = self.named("ford");
        Some(info::Demo::new(
            "The tide is coming in. Drag to lead your walkers to the Mount.",
            vec![
                info::Stroke::drag(0.4, 1.6, guide, ford),
                info::Stroke::drag(2.4, 1.6, ford, self.named("mount")),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Hammam",
            maker: "Florence Miailhe",
            place: "France",
            year: 1991,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The tide fills the bay of Mont-Saint-Michel at walking pace, channels first.",
            "Drag to lead the guide with the staff. The walkers follow.",
            "A moved channel leaves quicksand: bring the guide beside anyone stuck.",
            "The rules are above. What if the moon stopped pulling?",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::exhibits()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&bay::RULES, &self.game.bay.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        self.game.set_rule(&mut ctx.together, i, on);
    }
}

toy_kit::ios_shell!(Tides);

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<info::Exhibit> {
    museum::exhibits()
}
