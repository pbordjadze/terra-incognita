//! Gores (a working title): the Earth's skin as a globe maker's paper, peeled off its ball and pulled flat.
//! A sphere's surface can't lie flat without stretching. Globe makers printed the Earth flat as twelve
//! pointed strips (gores) and pasted them wet onto a ball; Mercator, who engraved a set himself in 1541, went
//! the other way in Duisburg in 1569: he stretched the gores until they closed, and every row up and down by
//! as much, so that small shapes keep their true shape. That is the map on every wall and in every web map,
//! and why Greenland there looks as large as Africa (skin.rs).
//!
//! Drawn as his gores were made: cut into copper by the burin, printed black on laid paper, washed by a
//! colourist (engrave.wgsl). The ball turns; a tap (or a moment's wait at first) peels its skin off, gore by
//! gore; four brass hands take the corners, and a finger on a hand stretches the sheet into his map, a finger
//! on the paper pulls it like wet paper, and a tap on the table pastes it back on the ball. painting-company:
//! the backlog's stretched Earth.

pub mod hands;
mod render;
pub mod sheet;
pub mod skin;
pub mod sound;

use sheet::{Event, Sheet, View};
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// Duisburg, where Mercator made his map of 1569, and where the city's museum keeps his globes.
pub const PLACE: (f64, f64) = (6.7623, 51.4344);
/// The rules' switches' words (sheet.rs numbers them).
pub const RULE_WORDS: [&str; sheet::RULES] = [
    "Cut into twelve gores",
    "Keep shapes true",
    "Equal circles",
    "Compass lines",
];
/// A tap: quicker than this, and moving less than this many points.
const TAP_S: f64 = 0.4;
const TAP_PT: f64 = 14.0;
/// The skin comes off by itself this long after the toy opens, if no one has touched it.
const FIRST_PEEL_S: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Ball { last: [f32; 2] },
    Hand,
    Paper,
    Table,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    down: [f64; 2],
    t: f64,
    moved: f64,
    hold: Hold,
}

pub struct Gores {
    sheet: Sheet,
    view: View,
    render: render::Render,
    painter: Painter,
    sound: sound::Sound,
    fingers: Vec<Finger>,
    t: f64,
    touched: bool,
    reduce_motion: bool,
    motion: f32,
}

impl Gores {
    fn px(&self, e: &PointerEvent) -> [f32; 2] {
        [e.x as f32 * self.view.ppp, e.y as f32 * self.view.ppp]
    }

    fn table(&self, px: [f32; 2]) -> [f32; 2] {
        self.view.table(px, self.sheet.zoom(&self.view))
    }

    /// What a finger coming down at `px` takes hold of.
    fn take(&mut self, id: u64, px: [f32; 2]) -> Hold {
        if !self.sheet.flat() {
            return Hold::Ball { last: px };
        }
        let reach = 30.0 * self.view.ppp;
        let near = hands::CORNERS
            .iter()
            .map(|&(sx, sy)| {
                let h = hands::hand_px(&self.sheet, &self.view, sx, sy);
                ((h[0] - px[0]).hypot(h[1] - px[1]), sx, sy)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, sx, sy)) = near {
            if d < reach && self.sheet.grip.is_none() {
                let at = self.table(px);
                self.sheet.take_hand(id, sx, sy, at);
                return Hold::Hand;
            }
        }
        if let Some((lon, lat, k)) = self.sheet.touched(px, 22.0 * self.view.ppp) {
            let at = self.table(px);
            if self.sheet.take_paper(id, at, lon, lat, k) {
                return Hold::Paper;
            }
        }
        Hold::Table
    }

    fn finger_down(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        self.touched = true;
        if self.fingers.len() >= 5 || self.fingers.iter().any(|f| f.id == e.id) {
            return;
        }
        let hold = self.take(e.id, self.px(e));
        if hold == Hold::Hand {
            ctx.haptic();
        }
        self.fingers.push(Finger {
            id: e.id,
            down: [e.x, e.y],
            t: e.t,
            moved: 0.0,
            hold,
        });
    }

    fn finger_moved(&mut self, e: &PointerEvent) {
        let px = self.px(e);
        let at = self.table(px);
        let r = self.view.scale * self.sheet.zoom(&self.view);
        let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
            return;
        };
        f.moved = f.moved.max((e.x - f.down[0]).hypot(e.y - f.down[1]));
        match &mut f.hold {
            Hold::Ball { last } => {
                // a drag across the ball turns it
                let dx = (px[0] - last[0]) / r;
                *last = px;
                if self.sheet.on_ball() {
                    self.sheet.spin += dx;
                    self.sheet.spin_v = 0.0;
                }
            }
            Hold::Hand => self.sheet.drag_hand(at),
            Hold::Paper => self.sheet.drag_paper(e.id, at),
            Hold::Table => {}
        }
    }

    fn finger_up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
            return;
        };
        let f = self.fingers.remove(i);
        let tap = e.phase == Phase::Up && e.t - f.t < TAP_S && f.moved < TAP_PT;
        match f.hold {
            Hold::Hand => self.sheet.let_go_hand(e.id),
            Hold::Paper => self.sheet.let_go_paper(e.id),
            Hold::Ball { .. } if tap && self.sheet.on_ball() => {
                self.sheet.peel_off();
                ctx.haptic();
            }
            Hold::Table if tap => {
                self.sheet.paste_back();
                ctx.haptic();
            }
            _ => {}
        }
    }

    fn events(&mut self) {
        for e in std::mem::take(&mut self.sheet.events) {
            self.sound.cue(match e {
                Event::Tear(_, pan) => sound::Cue::Tear(pan),
                Event::Pasted(_, pan) => sound::Cue::Pasted(pan),
                Event::Took(lat, pan) => {
                    let d = ((lat / std::f32::consts::PI + 0.5) * 10.0).round() as i32;
                    sound::Cue::Pluck(d, pan)
                }
                Event::Grip(pan) => sound::Cue::Click(pan),
            });
        }
    }
}

impl Toy for Gores {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let view = View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32);
        Ok(Gores {
            sheet: Sheet::new(),
            view,
            render: render::Render::new(&ctx.gpu, ctx.assets.as_ref())?,
            painter: Painter::new(&ctx.gpu),
            sound: sound::Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            touched: false,
            reduce_motion: ctx.reduce_motion,
            motion: 0.0,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        match self.render.warm(&ctx.gpu) {
            Ok(done) => done,
            Err(e) => {
                toy_kit::log(&format!("gores: the plates would not load: {e}"));
                true
            }
        }
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => self.finger_down(ctx, &e),
            Phase::Move => self.finger_moved(&e),
            Phase::Up | Phase::Cancel => self.finger_up(ctx, &e),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.reduce_motion = ctx.reduce_motion;
        if ctx.width as f32 != self.view.w || ctx.height as f32 != self.view.h {
            self.resize(ctx);
        }
        if !self.touched && self.t > FIRST_PEEL_S && self.sheet.on_ball() {
            self.sheet.peel_off();
        }
        if !self.touched {
            self.sheet.self_stretch(dt as f32);
        }
        self.sheet.step(dt as f32, self.reduce_motion);
        self.events();
        let moved = self.sheet.take_motion();
        let rate = if dt > 0.0 { moved / dt as f32 } else { 0.0 };
        self.motion += (rate - self.motion) * 0.3;
        let shape = self.sheet.shape;
        let pulls: f32 = self.sheet.pulls.iter().map(|p| p.d[0].hypot(p.d[1])).sum();
        let held = !self.fingers.is_empty() && self.sheet.flat();
        self.sound
            .set(0.5 * (shape.close + shape.tall), pulls, self.motion, held);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.sheet.mesh(&self.view);
        let ppp = self.view.ppp;
        let u = render::Uniform {
            size: [self.view.w, self.view.h],
            ppp,
            time: self.t as f32,
            flags: [
                self.sheet.on[sheet::CIRCLES] as u8 as f32,
                self.sheet.on[sheet::RHUMBS] as u8 as f32,
                self.sheet.shape.tall,
                self.sheet.shape.top(),
            ],
            // the light up and to the left: shadows fall right and down, a table unit's height this far
            shadow: [
                0.16 * self.view.scale,
                0.22 * self.view.scale,
                0.70,
                self.sheet.strain(),
            ],
        };
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.render
            .render(&ctx.gpu, &mut enc, target, size, &u, &self.sheet.verts);
        hands::paint(&mut self.painter, &self.sheet, &self.view);
        self.painter.render(&ctx.gpu, &mut enc, target, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.view.ppp as f64;
        let mut out = vec![(
            "ball".to_string(),
            [
                self.view.centre[0] as f64 / k,
                self.view.centre[1] as f64 / k,
            ],
        )];
        for (name, (sx, sy)) in ["hand-ne", "hand-nw", "hand-se", "hand-sw"]
            .iter()
            .zip(hands::CORNERS)
        {
            let h = hands::hand_px(&self.sheet, &self.view, sx, sy);
            out.push((name.to_string(), [h[0] as f64 / k, h[1] as f64 / k]));
        }
        // Greenland's middle on the flat sheet, and an empty piece of table
        let g = self
            .sheet
            .shape
            .flat(-41f32.to_radians(), 72f32.to_radians(), 4);
        let g = self.view.screen(g, 1.0);
        out.push(("greenland".to_string(), [g[0] as f64 / k, g[1] as f64 / k]));
        out.push((
            "table".to_string(),
            [0.5 * self.view.w as f64 / k, 0.93 * self.view.h as f64 / k],
        ));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let k = self.view.ppp as f64;
        let mut strokes = Vec::new();
        let mut start = 0.4;
        if !self.sheet.flat() {
            let c = [
                self.view.centre[0] as f64 / k,
                self.view.centre[1] as f64 / k,
            ];
            strokes.push(Stroke::tap(0.3, c));
            start = 3.6;
        }
        // the tap is a touch, so the hands then wait for the reader: the demo draws one out. Already flat
        // and untouched, the hands draw the sheet out to Mercator's by themselves: the demo waits for
        // that, then pushes the north-east hand back in, the map going back to its gores.
        let waits = self.sheet.flat() && !self.touched;
        let stretch = if waits {
            1.0
        } else if self.sheet.flat() {
            self.sheet.stretch
        } else {
            0.0
        };
        if waits {
            start += (1.0 - self.sheet.stretch.clamp(0.0, 1.0)) as f64 * 3.0 + 0.8;
        }
        let mut flat = Sheet::new();
        flat.peel = 1.0;
        flat.peel_to = 1.0;
        flat.stretch = stretch;
        flat.shape = skin::Shape {
            close: stretch,
            tall: if self.sheet.on[sheet::TRUE_SHAPES] {
                stretch
            } else {
                0.0
            },
            cut: if self.sheet.on[sheet::CUT] { 1.0 } else { 0.0 },
        };
        let h = hands::hand_px(&flat, &self.view, 1.0, 1.0);
        let from = [h[0] as f64 / k, h[1] as f64 / k];
        let to = if stretch > 0.5 {
            [from[0] - 60.0, from[1] + 50.0]
        } else {
            [from[0] + 34.0, from[1] - 70.0]
        };
        strokes.push(Stroke::drag(start, 1.6, from, to));
        Some(Demo::new(
            "A globe's paper skin. Drag a brass hand.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Globe makers printed the Earth as twelve paper strips and pasted them wet onto a ball. Will its skin lie flat again?",
            "Only in points. Closing the gaps stretches the paper; stretched as much up and down, shapes stay true. That is Mercator's map, and why Greenland looks as big as Africa.",
            "Drag a brass hand, or the paper. Tap the table to paste it back. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "his globe's engraved gores",
            maker: "Gerard Mercator",
            place: "Leuven",
            year: 1541,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULE_WORDS, &self.sheet.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if i < sheet::RULES {
            self.sheet.on[i] = on;
        }
    }

    fn save(&self) -> Option<String> {
        Some(
            serde_json::json!({ "on": self.sheet.on, "stretch": self.sheet.stretch, "flat": self.sheet.peel_to })
                .to_string(),
        )
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) else {
            return;
        };
        if let Some(s) = v
            .get("stretch")
            .and_then(|s| s.as_f64())
            .filter(|s| s.is_finite())
        {
            self.sheet.stretch = (s as f32).clamp(0.0, 1.0);
        }
        if v.get("flat")
            .and_then(|f| f.as_f64())
            .is_some_and(|f| f >= 1.0)
        {
            self.sheet.lie_flat();
            self.touched = true;
        }
    }
}

/// The museum's wall labels (see SOURCES.md for every quote and page).
fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Mercator's terrestrial globe",
            "Gerard Mercator, Leuven, 1541",
            "Its paper gores printed from copper plates he engraved, not woodblocks, and the first globe with compass lines: a steady course for each of 32 points.",
        )
        .see("See the globe at Greenwich", "https://www.rmg.co.uk/collections/objects/rmgc-object-19783"),
        Exhibit::sound(
            "Lute and viols of the Low Countries",
            "Pierre Phalèse, Leuven, 1547",
            "Leuven printed its first lute books in Mercator's years there. Every touch plucks a lute; every stretch bows a string, tighter and higher.",
        )
        .see("Read about Phalèse", "https://en.wikipedia.org/wiki/Pierre_Phal%C3%A8se"),
        Exhibit::real(
            "A ball's skin will not lie flat",
            "Gauss, 1827; Mercator, 1569",
            "No map of a sphere keeps both shapes and sizes. Mercator kept shapes, so a steady compass course is a straight line, and the poles swell without end.",
        )
        .see("Read about the 1569 map", "https://en.wikipedia.org/wiki/Mercator_1569_world_map"),
        Exhibit::place(
            "Kultur- und Stadthistorisches Museum, Duisburg",
            "The Mercator Treasure Chamber",
            "His globes, atlases and maps, in the city where he drew the map of 1569.",
        )
        .see("Plan a visit", "https://www.duisburg.de/microsites/visit_duisburg/discover_the_city/museums/kultur-und-stadthistorisches-museum"),
    ]
}

toy_kit::ios_shell!(Gores);
