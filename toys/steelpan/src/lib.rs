//! Steelpan (a working title): a low-C tenor pan in a panyard in Laventille, Port of Spain, in Panorama
//! season, seen from above as its player sees it. Its 29 notes lie in Anthony Williams's fourths and fifths
//! (`pan.rs`), each dent tuned so that it rings its octave and twelfth too, and the band keeps time and
//! chords round it (`music.rs`). A finger plays it: a tap strikes a note, a held finger rolls it, a drag
//! strums across, and the band follows whatever is played; the iron on the floor starts a Panorama round, the
//! tune's notes falling onto their dents as drops of paint to strike as they land. Left alone, it plays
//! itself.
//!
//! It is painted as Carmen D'Avino painted the player piano in *Pianissimo* (New York, 1963): a real
//! instrument shot a frame at a time, a little more paint laid on between shots, each key taking a colour as
//! it sounds (`coat.rs`). The steel is drawn once (`steel.wgsl`); every drawing the paint is laid again on it
//! (`toy_kit::paint`), and the camera photographs it (`camera.wgsl`). The sound is the pan itself, modelled,
//! and the band through a 1963 tape (`sound.rs`).

pub mod coat;
pub mod music;
pub mod pan;
mod picture;
pub mod sound;
mod words;
pub use words::museum;

use coat::{Coat, Rng};
use music::{Band, Mode};
use pan::{Note, COUNT};
use sound::{Ev, Kind, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Laventille, on the hill east of Port of Spain (lon, lat).
pub const PLACE: (f64, f64) = (-61.4935, 10.6560);

/// Drawings a second: twelve while free (each shot twice), twenty-four in a round, where the drops must fall
/// smoothly to be struck.
const DRAWINGS: f64 = 12.0;
const ROUND_DRAWINGS: f64 = 24.0;

/// The switches: the layout, the tuner's work, and the steel's coupling.
pub const RULES: [&str; 3] = ["Fourths and fifths", "Tuned dents", "Notes ring along"];

const STEEL: &str = include_str!("steel.wgsl");
const CAMERA: &str = include_str!("camera.wgsl");

/// A finger on the pan.
#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    dent: Option<usize>,
    at: [f64; 2],
    /// when it came onto its dent, and the next stroke of its roll
    since: f64,
    next_roll: f64,
    rolls: u32,
}

/// One of the toy's own player's sticks.
#[derive(Clone, Copy, Debug, Default)]
struct Stick {
    from: [f64; 2],
    from_t: f64,
    to: [f64; 2],
    to_t: f64,
}

/// Where things are on this screen (pixels).
#[derive(Clone, Copy, Debug)]
struct Place {
    centre: [f64; 2],
    r: f64,
    iron: [f64; 2],
    iron_r: f64,
}

pub struct Steelpan {
    notes: [Note; COUNT],
    pitches: [u8; COUNT],
    on: [bool; 3],
    band: Band,
    sound: Sound,
    coat: Coat,
    painter: Painter,
    steel: Layer,
    steel_bd: Backdrop,
    steel_drawn: bool,
    sheet: Layer,
    camera: Backdrop,
    fingers: Vec<Finger>,
    sticks: [Stick; 2],
    hand: usize,
    /// the toy's own player's strokes sent, waiting to land in the picture
    landing: Vec<(f64, u8, f32)>,
    auto_buf: Vec<(f64, u8, f32)>,
    /// each cue's paint dealt with (struck or dripped)
    dealt: Vec<bool>,
    /// when each dent last sounded, for its shimmer
    rang: [f64; COUNT],
    iron_struck: f64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    drawing: i64,
    drawn: Option<i64>,
    rng: Rng,
}

impl Steelpan {
    fn place(&self) -> Place {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        if h >= w * 1.2 {
            let r = (0.465 * w).min(0.3 * h);
            let centre = [0.5 * w, 0.43 * h];
            let iron_r = 0.12 * w;
            let iron = [
                0.3 * w,
                (centre[1] + r + 0.5 * (h - centre[1] - r)).min(h - iron_r * 1.6),
            ];
            Place {
                centre,
                r,
                iron,
                iron_r,
            }
        } else {
            let r = 0.44 * h.min(w * 0.6);
            let centre = [0.42 * w, 0.5 * h];
            let iron_r = 0.14 * h;
            let iron = [
                (centre[0] + r + 0.5 * (w - centre[0] - r)).min(w - iron_r * 1.4),
                0.66 * h,
            ];
            Place {
                centre,
                r,
                iron,
                iron_r,
            }
        }
    }

    /// A point on screen (points) as the face's units.
    fn face(&self, e: &PointerEvent) -> [f64; 2] {
        let p = self.place();
        [
            (e.x * self.ppp - p.centre[0]) / p.r,
            (e.y * self.ppp - p.centre[1]) / p.r,
        ]
    }

    /// The face's units as points on screen.
    fn pt(&self, f: [f64; 2]) -> [f64; 2] {
        let p = self.place();
        [
            (p.centre[0] + f[0] * p.r) / self.ppp,
            (p.centre[1] + f[1] * p.r) / self.ppp,
        ]
    }

    fn dent_of(&self, midi: u8) -> Option<usize> {
        self.pitches.iter().position(|&m| m == midi)
    }

    /// Strikes dent `d` at `at` (face) at time `t`: the sound (from `t`, so at once for a finger), the paint,
    /// the band's hearing of it. `paint`: whether this stroke lays paint (a roll lays it every few strokes).
    fn strike(&mut self, d: usize, at: [f64; 2], vel: f64, t: f64, paint: bool, finger: bool) {
        let midi = self.pitches[d];
        let hz = pan::hz(midi) as f32;
        let tuned = self.on[1];
        let mut along = [(0.0f32, 0.0f32); 4];
        let ringers = pan::rings_with(&self.pitches, midi);
        if self.on[2] && tuned {
            for (k, &(i, part, w)) in ringers.iter().enumerate() {
                if i < COUNT {
                    along[k] = ((pan::hz(self.pitches[i]) * part as f64) as f32, w);
                }
            }
        }
        self.sound.play(Ev {
            t,
            x: at[0] as f32,
            kind: Kind::Pan {
                hz,
                vel: vel as f32,
                tuned,
                along,
                mine: true,
            },
        });
        self.rang[d] = t;
        if paint {
            let n = self.notes[d];
            self.coat
                .strike(&n, d, at, pan::colour(midi), vel, t, tuned);
            if self.on[2] && tuned {
                for &(i, _, _) in ringers.iter() {
                    if i < COUNT {
                        let ni = self.notes[i];
                        self.coat.along(&ni, i, pan::colour(self.pitches[i]), t);
                    }
                }
            }
        }
        if finger {
            let in_round = matches!(self.band.mode, Mode::Round { .. });
            if let Some(c) = self.band.struck(midi, t) {
                // struck on its drop: a stripe of its colour round the rim, and the dealt list knows
                if let Some(x) = self.dealt.get_mut(c) {
                    *x = true;
                }
            } else if in_round {
                // in the section, a stroke off its drop is a player's real slip: the stick catching the
                // note's groove, a dull clank under the note
                self.sound.play(Ev {
                    t,
                    x: at[0] as f32,
                    kind: Kind::Dead { vel: 0.55 },
                });
            }
        }
        self.drawn = None;
    }

    fn dead(&mut self, at: [f64; 2], vel: f32, t: f64) {
        self.sound.play(Ev {
            t,
            x: at[0] as f32,
            kind: Kind::Dead { vel },
        });
        self.drawn = None;
    }

    /// The iron struck by a finger: a Panorama round begins.
    fn iron(&mut self, t: f64) {
        self.sound.play(Ev {
            t,
            x: -0.4,
            kind: Kind::Iron {
                vel: 1.0,
                open: true,
            },
        });
        self.iron_struck = t;
        self.band.start_round(t);
        self.coat.wipe(t);
        self.dealt.clear();
        self.dealt.resize(self.band.cues.len(), false);
        self.landing.clear();
        self.drawn = None;
    }

    /// The rolls of held fingers, and the toy's own player's strokes landing.
    fn play(&mut self, t: f64) {
        for k in 0..self.fingers.len() {
            let f = self.fingers[k];
            let Some(d) = f.dent else { continue };
            if t - f.since < 0.22 || k >= 4 {
                continue;
            }
            let mut next = f.next_roll.max(f.since + 0.22);
            let mut rolls = f.rolls;
            // fourteen strokes a second, the two sticks in turn, sent a little ahead so each sounds at its time
            while next < t + 0.05 {
                let alt = if rolls.is_multiple_of(2) { 0.0 } else { 0.06 };
                let paint = rolls.is_multiple_of(4);
                self.strike(d, f.at, 0.4 + alt, next, paint, false);
                next += 1.0 / 14.0;
                rolls += 1;
            }
            self.fingers[k].next_roll = next;
            self.fingers[k].rolls = rolls;
        }
        // the toy's own player
        let mut buf = std::mem::take(&mut self.auto_buf);
        self.band.run(t, &self.sound, &mut buf);
        for &(at, midi, vel) in &buf {
            if let Some(d) = self.dent_of(midi) {
                let n = self.notes[d];
                // its sound now, for its time; its stick on its way
                let spot = [
                    n.at[0] + n.wide * 0.25 * self.rng.signed(),
                    n.at[1] + n.wide * 0.25 * self.rng.signed(),
                ];
                self.sound_auto(d, spot, vel as f64, at);
                let h = self.hand;
                self.hand = 1 - h;
                let s = &mut self.sticks[h];
                let cur = picture::stick_at(s, t);
                *s = Stick {
                    from: cur,
                    from_t: t,
                    to: spot,
                    to_t: at,
                };
                if self.landing.len() < 64 {
                    self.landing.push((at, d as u8, vel));
                }
            }
        }
        self.auto_buf = buf;
        // strokes landing now lay their paint
        let mut k = 0;
        while k < self.landing.len() {
            let (at, d, vel) = self.landing[k];
            if at <= t {
                self.landing.swap_remove(k);
                let d = d as usize;
                let n = self.notes[d];
                let spot = self
                    .sticks
                    .iter()
                    .map(|s| s.to)
                    .find(|p| pan::ellipse(&n, *p) < 1.2)
                    .unwrap_or(n.at);
                let midi = self.pitches[d];
                self.coat
                    .strike(&n, d, spot, pan::colour(midi), vel as f64, at, self.on[1]);
                self.rang[d] = at;
                self.drawn = None;
            } else {
                k += 1;
            }
        }
        // the round's drops that no stick met drip grey
        for (i, c) in self.band.cues.iter().enumerate() {
            if c.missed && !self.dealt.get(i).copied().unwrap_or(true) {
                if let Some(d) = self.pitches.iter().position(|&m| m == c.midi) {
                    let n = self.notes[d];
                    self.coat.drip(&n, t);
                }
                if let Some(x) = self.dealt.get_mut(i) {
                    *x = true;
                }
            }
        }
    }

    /// The toy's own player's note, sent for its time (no paint yet: it lands with the stick).
    fn sound_auto(&mut self, d: usize, at: [f64; 2], vel: f64, t: f64) {
        let midi = self.pitches[d];
        let tuned = self.on[1];
        let mut along = [(0.0f32, 0.0f32); 4];
        if self.on[2] && tuned {
            for (k, &(i, part, w)) in pan::rings_with(&self.pitches, midi).iter().enumerate() {
                if i < COUNT {
                    along[k] = ((pan::hz(self.pitches[i]) * part as f64) as f32, w);
                }
            }
        }
        self.sound.play(Ev {
            t,
            x: at[0] as f32,
            kind: Kind::Pan {
                hz: pan::hz(midi) as f32,
                vel: vel as f32,
                tuned,
                along,
                mine: false,
            },
        });
    }
}

impl Toy for Steelpan {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.steel_bd.ready() && self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let steel = Layer::new(&ctx.gpu, size);
        let sheet = Layer::new(&ctx.gpu, size);
        let steel_bd = Backdrop::new(&ctx.gpu, "steelpan steel", STEEL);
        let camera = Backdrop::textured(&ctx.gpu, "steelpan camera", CAMERA, &sheet.view);
        let mut toy = Steelpan {
            notes: pan::notes(),
            pitches: pan::pitches(true),
            on: [true; 3],
            band: Band::new(0.0),
            sound: Sound::default(),
            coat: Coat::default(),
            painter: Painter::new(&ctx.gpu),
            steel,
            steel_bd,
            steel_drawn: false,
            sheet,
            camera,
            fingers: Vec::with_capacity(12),
            sticks: [Stick::default(); 2],
            hand: 0,
            landing: Vec::with_capacity(64),
            auto_buf: Vec::with_capacity(64),
            dealt: Vec::with_capacity(96),
            rang: [-10.0; COUNT],
            iron_struck: -10.0,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            drawing: 0,
            drawn: None,
            rng: Rng(0xC0FF_EE11),
        };
        // it opens with the player twice through the tune already, in the two keys before C (E, then A flat),
        // so the paint is on the whole face, the oldest of it drying and going
        toy.sticks[0] = Stick {
            from: [-0.3, 0.6],
            from_t: 0.0,
            to: [-0.3, 0.6],
            to_t: 0.0,
        };
        toy.sticks[1] = Stick {
            from: [0.3, 0.6],
            from_t: 0.0,
            to: [0.3, 0.6],
            to_t: 0.0,
        };
        toy.band.touched = -100.0;
        let history = [0i64, 1]
            .into_iter()
            .flat_map(|p| music::TUNE.iter().map(move |n| (p, n)));
        for (pass, &(bar, step, midi, strong)) in history {
            let first = -16 + 8 * pass;
            let midi = music::in_key(midi, music::shift_of(first));
            if let Some(d) = toy.dent_of(midi) {
                let at = ((first + bar as i64) as f64 * 16.0 + step as f64) * music::STEP - 0.2;
                let n = toy.notes[d];
                let vel = if strong { 0.62 } else { 0.45 };
                let mut r = toy.rng;
                let spot = [
                    n.at[0] + n.wide * 0.3 * r.signed(),
                    n.at[1] + n.wide * 0.3 * r.signed(),
                ];
                toy.rng = r;
                toy.coat
                    .strike(&n, d, spot, pan::colour(midi), vel, at, true);
            }
        }
        toy.band = Band::new(-0.2);
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.steel = Layer::new(&ctx.gpu, self.size);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "steelpan camera", CAMERA, &self.sheet.view);
        self.steel_drawn = false;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let f = self.face(&e);
        let pl = self.place();
        match e.phase {
            Phase::Down => {
                let ip = [e.x * self.ppp - pl.iron[0], e.y * self.ppp - pl.iron[1]];
                if (ip[0] * ip[0] + ip[1] * ip[1]).sqrt() < pl.iron_r * 1.1 {
                    self.iron(e.t);
                    ctx.haptic();
                    return;
                }
                let r = (f[0] * f[0] + f[1] * f[1]).sqrt();
                let dent = if r < 1.0 {
                    pan::under(&self.notes, f, 1.15)
                } else {
                    None
                };
                if let Some(d) = dent {
                    self.strike(d, f, 0.82, e.t, true, true);
                    ctx.haptic();
                } else if r < 1.07 {
                    self.dead(f, 0.8, e.t);
                    self.coat.scuff(f, e.t);
                    self.band.touched = e.t;
                } else {
                    // off the pan: a fleck of paint on the floor, and the stick's tap on the concrete
                    // the brighter half of the paints, so it reads on the dark floor
                    let c = pan::PAINTS[[1, 2, 3, 5, 9, 10][(self.rng.unit() * 6.0) as usize % 6]];
                    self.coat.floor(f, c, e.t);
                    self.dead(f, 0.35, e.t);
                }
                if self.fingers.len() < 10 {
                    self.fingers.push(Finger {
                        id: e.id,
                        dent,
                        at: f,
                        since: e.t,
                        next_roll: e.t + 0.22,
                        rolls: 0,
                    });
                }
            }
            Phase::Move => {
                let Some(k) = self.fingers.iter().position(|g| g.id == e.id) else {
                    return;
                };
                let r = (f[0] * f[0] + f[1] * f[1]).sqrt();
                let dent = if r < 1.0 {
                    pan::under(&self.notes, f, 1.0)
                } else {
                    None
                };
                let g = &mut self.fingers[k];
                g.at = f;
                if dent != g.dent {
                    g.dent = dent;
                    g.since = e.t;
                    g.next_roll = e.t + 0.22;
                    g.rolls = 0;
                    if let Some(d) = dent {
                        // a drag across the face strums it: each dent it crosses, struck
                        self.strike(d, f, 0.6, e.t, true, true);
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                self.fingers.retain(|g| g.id != e.id);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        self.sound.now(t);
        self.play(t);
        self.coat.dry(t);
        let rate = match self.band.mode {
            Mode::Round { .. } => ROUND_DRAWINGS,
            _ => DRAWINGS,
        } * if self.still { 0.5 } else { 1.0 };
        let d = (t * rate).floor() as i64;
        if d != self.drawing {
            self.drawing = d;
            self.drawn = None;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let pl = self.place();
        if !self.steel_drawn {
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            let w = [self.size[0] as f64, self.size[1] as f64];
            let params = BackdropParams {
                time: 0.0,
                scale: pl.r as f32,
                center: [
                    ((0.5 * w[0] - pl.centre[0]) / pl.r) as f32,
                    ((0.5 * w[1] - pl.centre[1]) / pl.r) as f32,
                ],
                p: [
                    ((pl.iron[0] - pl.centre[0]) / pl.r) as f32,
                    ((pl.iron[1] - pl.centre[1]) / pl.r) as f32,
                    (pl.iron_r / pl.r) as f32,
                    pl.r as f32,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ],
            };
            self.steel_bd
                .render(&ctx.gpu, &mut enc, &self.steel.view, self.size, &params);
            ctx.gpu.queue.submit([enc.finish()]);
            self.steel_drawn = true;
            self.drawn = None;
        }
        if self.drawn.is_none() {
            let d = self.drawing;
            self.draw_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let mut r = Rng(self.drawing as u64 ^ 0xA11CE);
        r.unit();
        let k = if self.still { 0.0 } else { 1.0 };
        let weave = [
            r.signed() * 1.1 * self.ppp * k,
            r.signed() * 0.8 * self.ppp * k,
        ];
        let flicker = 1.0 + 0.025 * r.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                (self.drawing.rem_euclid(9973)) as f32,
                flicker as f32,
                if self.still { 1.0 } else { 0.0 },
                self.ppp as f32,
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

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::with_capacity(COUNT + 3);
        for (i, n) in self.notes.iter().enumerate() {
            let m = self.pitches[i];
            let name = format!("{}{}", pan::NAMES[(m % 12) as usize], m / 12 - 1);
            out.push((name, self.pt(n.at)));
        }
        let pl = self.place();
        out.push((
            "iron".into(),
            [pl.iron[0] / self.ppp, pl.iron[1] / self.ppp],
        ));
        out.push((
            "floor".into(),
            [
                pl.iron[0] / self.ppp + pl.iron_r * 2.2 / self.ppp,
                pl.iron[1] / self.ppp,
            ],
        ));
        out.push(("between".into(), self.pt([0.0, -0.31])));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        words::demo(self)
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        if i == 0 {
            self.pitches = pan::pitches(on);
        }
    }
}

toy_kit::ios_shell!(Steelpan);
