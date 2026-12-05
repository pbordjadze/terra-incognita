//! Dallol (a working title): the hot springs of the Dallol dome in the Danakil Depression, Afar,
//! Ethiopia, below sea level. Brine at about 108 °C, its pH below zero, wells up through the salt;
//! as it cools its salt falls out at once, building cones, chimneys and rimmed terraces, and as its
//! iron meets the air the salt turns from white to green, yellow and at last rust (`brine.rs`,
//! `vent.rs`, `colour.rs`). Springs go dry and others open. A salt caravan walks the horizon.
//!
//! Drawn as a ZX Spectrum program would draw it (`scene.rs` into `screen.rs`'s display file, read out
//! by `ula.rs` as the ULA did), the field from low down (`view.rs`): 256 pixels across (and 512
//! down, taller than the machine's 192, to fill a phone), one ink and one
//! paper to each 8×8 cell, BRIGHT and FLASH, the border still but for the tape's stripes while it
//! loads, the beeper (`beeper.rs`) the only sound, one bit. A tap opens a spring; a hold heats one
//! until it boils and throws its brine up; a drag walks the guide where it goes; a shake loads the
//! field again from tape (`tape.rs`).

pub mod beeper;
pub mod brine;
pub mod colour;
pub mod guide;
pub mod land;
pub mod scene;
pub mod screen;
pub mod sprites;
pub mod tape;
pub mod tune;
pub mod ula;
pub mod vent;
pub mod view;

use beeper::Beeper;
use brine::{Event, Field};
use guide::Guide;
use scene::Program;
use screen::Screen;
use sprites::Caravan;
use tape::Tape;
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};
use ula::{Place, Ula, LINES};

/// The Dallol hydrothermal field (lon, lat; Wikipedia's 14°14′30″N 40°18′00″E).
pub const PLACE: (f64, f64) = (40.3, 14.2417);
pub const SEED: u32 = 0x1982_0423;

const TAP_S: f64 = 0.3;
const TAP_PT: f64 = 7.0;
const HOLD_S: f64 = 0.35;
const FINGERS: usize = 5;
/// The program goes round its loop 25 times a second.
const PROGRAM_HZ: f64 = 25.0;

struct Finger {
    id: u64,
    down: [f64; 2],
    down_t: f64,
    moved: bool,
    /// The spring it holds (its cell), once it has held long enough.
    spring: Option<(usize, usize)>,
    /// The field's cell under it now, if it is on the field.
    cell: Option<(f32, f32)>,
}

pub struct Dallol {
    field: Field,
    caravan: Caravan,
    guide: Guide,
    program: Program,
    /// The program's screen, and what the ULA is shown (the same, unless a tape is loading).
    screen: Screen,
    shown: Screen,
    tape: Option<Tape>,
    splashes: Vec<scene::Splash>,
    ula: Ula,
    beeper: Beeper,
    tune: tune::Tune,
    place: Place,
    fingers: Vec<Finger>,
    border: Vec<u8>,
    size: [u32; 2],
    ppp: f64,
    t: f64,
    drawn_at: Option<i64>,
    steady: bool,
    seed: u32,
}

impl Dallol {
    /// The field's cell under a point on the glass (points), read back through the view.
    fn cell(&self, p: [f64; 2]) -> Option<(f32, f32)> {
        let k = self.ppp as f32;
        let s = self.place.to_screen([p[0] as f32 * k, p[1] as f32 * k]);
        scene::pick(&self.field, s[0], s[1])
    }

    /// A cell's top on the glass (points), raised `up` Spectrum pixels.
    fn over(&self, gx: f32, j: f32, up: f32) -> [f64; 2] {
        let (cx, cj) = (gx as usize, j as usize);
        let p = view::screen(gx + 0.5, j + 0.5, self.field.top(cx, cj));
        self.points(p[0], p[1] - up)
    }

    /// A point of the screen (the Spectrum's pixels) in points on the glass.
    fn points(&self, x: f32, y: f32) -> [f64; 2] {
        let g = self.place.to_glass([x + 0.5, y + 0.5]);
        let k = self.ppp.max(0.01);
        [g[0] as f64 / k, g[1] as f64 / k]
    }

    fn feel(&mut self, ctx: &mut Ctx, events: &[Event]) {
        let mut best: Option<Haptic> = None;
        for e in events {
            let h = match e {
                Event::Geyser { .. } => Haptic::Thud,
                Event::Open { .. } | Event::Crunch { .. } => Haptic::Firm,
                Event::Pop { size, .. } if *size >= 1.0 => Haptic::Soft,
                _ => continue,
            };
            if best.is_none_or(|b| h as u8 > b as u8) {
                best = Some(h);
            }
        }
        if let Some(h) = best {
            ctx.feel(h);
        }
    }

    fn hold(&mut self) {
        for v in self.field.vents.iter_mut() {
            v.held = false;
        }
        let t = self.t;
        for i in 0..self.fingers.len() {
            let f = &self.fingers[i];
            if f.moved || t - f.down_t < HOLD_S {
                continue;
            }
            let at = match f.spring {
                Some((gx, j)) => vent::near(&self.field, gx as f32, j as f32, 2.0),
                None => None,
            };
            let at = at.or_else(|| {
                let (gx, j) = self.fingers[i].cell?;
                Some(
                    vent::near(&self.field, gx, j, 5.0)
                        .unwrap_or_else(|| vent::open(&mut self.field, gx as usize, j as usize)),
                )
            });
            if let Some(k) = at {
                let v = &mut self.field.vents[k];
                v.held = true;
                v.age = v.age.min(v.life - 5.0);
                self.fingers[i].spring = Some((v.gx, v.j));
            }
        }
    }

    /// The border's colour on each raster line down the glass. While the tape loads, the loader's
    /// stripes: the speaker's bit as the beam passed each line, blue when it was up, black when down.
    /// Otherwise it is still, and changed line by line as the beam goes down (as games split the
    /// border), so the night goes on above the picture, blue lines thinning out into black, and the
    /// salt below it, red lines over black for the brown of the old salt, thinning out lower down.
    fn stripe(&mut self) {
        let lines = self.lines();
        let loading = self.tape.is_some() && !self.steady;
        let first = self.place.first_line();
        let last = first + screen::H as f32 * self.place.scale / self.place.scale.max(1.0);
        let t0 = self.t - 0.02;
        for l in 0..lines {
            let lf = l as f32;
            self.border[l] = if loading {
                let t = t0 + l as f64 * beeper::LINE_S;
                if self.beeper.level(t).unwrap_or(false) {
                    colour::BLUE
                } else {
                    colour::BLACK
                }
            } else if lf < first {
                still_line(l, 1.0 - (first - lf) / 70.0, colour::BLUE)
            } else {
                still_line(l, 0.5 - (lf - last) / 80.0, colour::RED)
            };
        }
    }

    fn lines(&self) -> usize {
        ((self.size[1] as f32 / self.place.scale.max(1.0)).ceil() as usize).clamp(1, LINES)
    }

    fn reset_place(&mut self, ctx: &Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.place = Place::of(self.size[0] as f32, self.size[1] as f32);
    }
}

impl Toy for Dallol {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.ula.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        Ok(Dallol {
            field: land::field(SEED),
            caravan: Caravan::new(),
            guide: Guide::new(48.0, 36.0),
            program: Program::new(),
            screen: Screen::new(),
            shown: Screen::new(),
            tape: None,
            splashes: Vec::with_capacity(32),
            ula: Ula::new(&ctx.gpu),
            beeper: Beeper::new(),
            tune: tune::Tune::new(),
            place: Place::of(size[0] as f32, size[1] as f32),
            fingers: Vec::with_capacity(FINGERS),
            border: vec![0; LINES],
            size,
            ppp: ctx.ppp,
            t: 0.0,
            drawn_at: None,
            steady: ctx.reduce_motion,
            seed: SEED,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.reset_place(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let cell = self.cell([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    down: [e.x, e.y],
                    down_t: self.t,
                    moved: false,
                    spring: None,
                    cell,
                });
            }
            Phase::Move => {
                let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
                    return;
                };
                f.cell = cell;
                if f.spring.is_none() && (e.x - f.down[0]).hypot(e.y - f.down[1]) > TAP_PT {
                    f.moved = true;
                }
                if let (true, Some(c)) = (f.moved, cell) {
                    self.guide.target = c;
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.swap_remove(i);
                let quick = self.t - f.down_t < TAP_S && !f.moved && f.spring.is_none();
                if let (true, Phase::Up, Some((gx, j))) = (quick, e.phase, f.cell) {
                    match vent::near(&self.field, gx, j, 3.5) {
                        Some(k) => vent::gulp(&mut self.field, k),
                        None => {
                            vent::open(&mut self.field, gx as usize, j as usize);
                        }
                    }
                }
            }
        }
    }

    fn shaken(&mut self, _ctx: &mut Ctx) {
        if self.tape.is_some() {
            return;
        }
        self.tape = Some(Tape::new());
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let on = self.field.on;
        self.field = land::field(self.seed);
        self.field.on = on;
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        if ctx.width != self.size[0] || ctx.height != self.size[1] {
            self.reset_place(ctx);
        }
        self.beeper.tick(self.t);
        self.tune.tick(dt as f32);
        self.hold();
        self.field.keep_clear = (self.guide.gx, self.guide.j);
        self.field.advance(dt as f32);
        if self.guide.walk(&mut self.field, dt as f32) {
            self.tune.step(&mut self.beeper, false);
        }
        if self.caravan.walk(dt as f32) {
            self.tune.step(&mut self.beeper, true);
        }
        let events = std::mem::take(&mut self.field.events);
        self.feel(ctx, &events);
        for s in self.splashes.iter_mut() {
            s.left -= dt as f32;
        }
        self.splashes.retain(|s| s.left > 0.0);
        for e in &events {
            self.tune.hear(&mut self.beeper, e);
            if let Event::Pop { x, y, size } = *e {
                if self.splashes.len() < 32 {
                    self.splashes.push(scene::Splash {
                        x,
                        y,
                        big: size >= 0.7,
                        left: 0.12 + 0.1 * size,
                    });
                }
            }
        }
        self.field.events = events;
        self.field.events.clear();
        let hot = self
            .field
            .vents
            .iter()
            .filter(|v| v.held)
            .map(|v| v.heat)
            .fold(None, |a: Option<f32>, h| Some(a.map_or(h, |a| a.max(h))));
        if let Some(h) = hot {
            self.tune.heating(&mut self.beeper, h);
        }
        if let Some(tape) = self.tape.as_mut() {
            tape.run(&mut self.beeper, dt as f32);
            if tape.done() {
                self.tape = None;
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let k = (self.t * PROGRAM_HZ).floor() as i64;
        if self.drawn_at != Some(k) {
            self.drawn_at = Some(k);
            self.program.frame(
                &mut self.screen,
                &self.field,
                &self.caravan,
                &self.guide,
                &self.splashes,
            );
            match &self.tape {
                Some(tape) => tape.show(&self.screen, &mut self.shown),
                None => self.shown.bytes.copy_from_slice(&self.screen.bytes),
            }
            self.ula.load(&ctx.gpu, &self.shown.bytes);
        }
        self.stripe();
        self.ula.load_border(&ctx.gpu, &self.border);
        // FLASH: ink and paper swap every 16 frames of the 50 a second
        let flash = !self.steady && ((self.t * 50.0) as i64 / 16) % 2 == 1;
        let lines = self.lines();
        self.ula
            .draw(&ctx.gpu, target, self.size, self.place, flash, lines);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.beeper.speaker())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        if self.ppp <= 0.0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(6);
        if let Some(v) = self.field.vents.iter().find(|v| v.alive) {
            let m = vent::mouth(&self.field, v);
            out.push(("spring".into(), self.points(m[0], m[1])));
        }
        out.push(("mound".into(), self.over(58.0, 40.0, 0.0)));
        out.push(("rim left".into(), self.over(50.0, 50.0, 0.0)));
        out.push(("rim right".into(), self.over(78.0, 48.0, 0.0)));
        let g = self.guide.feet(&self.field);
        out.push(("guide".into(), self.points(g[0], g[1] - 8.0)));
        out.push(("sky".into(), self.points(128.0, 30.0)));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (mound, spring) = (get("mound")?, get("spring")?);
        Some(Demo::new(
            "Dallol's acid springs. Tap to open; hold to heat.",
            vec![Stroke::tap(0.5, mound), Stroke::hold(1.6, 2.6, spring)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Brine at 108 °C, its pH below zero, wells up through the salt of Dallol, below sea level.",
            "Cooling, it drops its salt: chimneys, terraces. What turns white to green, yellow, rust? Its iron, meeting the air.",
            "Tap to open a spring, hold to heat it, drag to walk.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "the ZX Spectrum",
            maker: "Sinclair Research",
            place: "Cambridge",
            year: 1982,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&brine::RULES, &self.field.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.field.on.get_mut(i) {
            *r = on;
        }
    }
}

/// A still border line: `ink` on that share of the lines (an ordered spread of them), black between.
fn still_line(l: usize, share: f32, ink: u8) -> u8 {
    // the golden ratio spreads the lines evenly at any share
    if (l as f32 * 0.618_034).fract() < share.clamp(0.0, 1.0) * 0.6 {
        ink
    } else {
        colour::BLACK
    }
}

fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "ZX Spectrum",
            "Sinclair Research, Cambridge, 1982",
            "256 by 192 dots, and only two colours in each square of eight by eight.",
        )
        .see(
            "See one at the Science Museum Group",
            "https://collection.sciencemuseumgroup.org.uk/objects/co62580/sinclair-zx-spectrum-microcomputer-1982-1985",
        ),
        Exhibit::sound(
            "BEEP",
            "The Spectrum's own loudspeaker, one bit, 1982",
            "One note at a time, a length and a pitch in semitones from middle C.",
        )
        .see(
            "Read the manual's chapter on BEEP",
            "https://worldofspectrum.org/ZXBasicManual/zxmanchap19.html",
        ),
        Exhibit::real(
            "A polyextreme hydrothermal system controlled by iron",
            "Kotopoulou, García-Ruiz and others, ACS Earth and Space Chemistry, 2018",
            "Fresh salt is white; as its iron oxidises it turns green, yellow, and finally red.",
        )
        .see(
            "Read the paper",
            "https://pmc.ncbi.nlm.nih.gov/articles/PMC6380227/",
        ),
        Exhibit::place(
            "Dallol, in Ethiopia's Afar region",
            "Below sea level, in one of the hottest places on Earth",
            "Tours drive three or four hours down from Mekele, with a guide and an escort. Read the travel advice first.",
        )
        .see(
            "Read the UK's travel advice for Ethiopia",
            "https://www.gov.uk/foreign-travel-advice/ethiopia",
        ),
    ]
}

toy_kit::ios_shell!(Dallol);
