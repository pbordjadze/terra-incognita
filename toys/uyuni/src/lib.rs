//! Uyuni (a working title): the Salar de Uyuni in Bolivia, 3,656 m up, the largest salt flat in the world. A
//! few centimetres of rain lie on it and make the world's largest mirror, broken only by wind and by steps;
//! as the water goes the crust grows ridges in polygons drawn by convection in the salty ground water beneath
//! (`salt.rs`, `cells.rs`), and the next rain dissolves them. A tap is a step that sends rings across the
//! mirrored sky (`water.rs`), a drag walks, a shake brings the squall.
//!
//! Drawn as Jim Blinn and Martin Newell drew the first reflection-mapped object, the Utah teapot (University
//! of Utah, 1976): the flat is a surface whose normal is known at every picture element, and the ray from the
//! eye reflected about it looks up a painted environment, a sky in flat paint-program fills stored by its two
//! polar angles (`sky.rs`); one sample a picture element into a 512-line frame buffer (`frame.wgsl`), and the
//! frame photographed off a black-and-white tube three times through colour filters (`film.wgsl`). Heard as
//! a MUSIC V orchestra of the same decade (`sound.rs`). painting-company row 0 (toy batch five).

pub mod cells;
pub mod fft;
pub mod render;
pub mod salt;
pub mod sky;
pub mod sound;
pub mod view;
pub mod water;

use render::{Render, Uniform};
use salt::{Salt, FLOOD_M, RIDGE_M, RULES, SIDE};
use sky::Painting;
use sound::{Note, Sound, ROWS};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::{View, EYE_M, PITCH, TAN_HALF};
use water::{Ring, Water};

/// Where it is: the Salar de Uyuni, near Isla Incahuasi (lon, lat).
pub const PLACE: (f64, f64) = (-67.62, -20.24);

/// A finger moved this far (points) is a drag, not a tap.
const SLOP: f64 = 10.0;
/// Turning: radians a point of horizontal drag; walking: metres a point of vertical drag.
const TURN: f32 = 0.0045;
const WALK: f32 = 0.012;
/// A stride (metres): each one a footstep.
const STRIDE: f32 = 0.75;
/// The sky's clouds drift round the painted sphere this fast (radians a second).
const DRIFT: f32 = 0.0035;
/// Sky rows painted a warm slice.
const ROWS_A_SLICE: usize = 128;

struct Finger {
    id: u64,
    from: [f64; 2],
    last: [f64; 2],
    dragged: bool,
}

pub struct Uyuni {
    render: Render,
    painting: Painting,
    sky_sent: bool,
    salt: Salt,
    water: Water,
    view: View,
    sound: Sound,
    finger: Option<Finger>,
    walked: f32,
    left_foot: bool,
    drone_yaw: f32,
    rain_due: f32,
    crust: Vec<Vec<u8>>,
    crust_in: u32,
    crust_dirty: bool,
    t: f64,
    frame: u32,
    drift: f32,
    size_pt: [f64; 2],
    still: bool,
    seed: u32,
}

impl Uyuni {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32
    }

    fn screen01(&self, p: [f64; 2]) -> [f32; 2] {
        [
            (p[0] / self.size_pt[0].max(1.0)) as f32,
            (p[1] / self.size_pt[1].max(1.0)) as f32,
        ]
    }

    /// A ring note for a ring at `at`: its pitch from the scale, its timbre the sky its water reflects.
    fn ring_note(&mut self, at: [f32; 2], drop: bool, loud: f32) -> Note {
        let d = [at[0] - self.view.at[0], at[1] - self.view.at[1]];
        let dist = (d[0] * d[0] + d[1] * d[1]).sqrt().max(0.3);
        let el = (EYE_M / dist).atan().to_degrees();
        let row = ROWS
            .iter()
            .enumerate()
            .min_by(|a, b| (a.1 - el).abs().total_cmp(&(b.1 - el).abs()))
            .map(|(i, _)| i)
            .unwrap_or(0);
        let r = self.view.right();
        let pan = ((d[0] * r[0] + d[1] * r[1]) / dist).clamp(-1.0, 1.0);
        let degree = (self.rand() * 7.0) as i32;
        let (root, decay) = if drop { (880.0, 0.12) } else { (196.0, 0.9) };
        Note::Ring {
            hz: toy_kit::sound::pentatonic(root, degree),
            amp: loud / (1.0 + dist * 0.12),
            decay,
            row,
            pan,
        }
    }

    /// A footfall at a place: a ring if it is under water, a print and a crunch if the crust is dry.
    fn step_at(&mut self, at: [f32; 2], ctx: &mut Ctx) {
        if self.salt.wet(at) {
            self.water.add(Ring {
                at,
                age: 0.0,
                slope: 0.5,
                drop: false,
            });
            let n = self.ring_note(at, false, 0.85);
            self.sound.play(&[n]);
        } else {
            self.salt.press(at, -self.view.yaw);
            let r = self.view.right();
            let d = [at[0] - self.view.at[0], at[1] - self.view.at[1]];
            let pan = (d[0] * r[0] + d[1] * r[1]).clamp(-1.0, 1.0);
            self.sound.play(&[Note::Crunch { amp: 0.8, pan }]);
        }
        ctx.haptic();
    }

    /// Walking: the view moves, and every stride a foot comes down a little ahead.
    fn walk(&mut self, metres: f32, ctx: &mut Ctx) {
        let f = self.view.forward();
        self.view.at = [
            self.view.at[0] + f[0] * metres,
            self.view.at[1] + f[1] * metres,
        ];
        // keep the walker's numbers small: the crust repeats every SIDE metres
        for a in &mut self.view.at {
            if a.abs() > SIDE * 64.0 {
                *a = a.rem_euclid(SIDE);
            }
        }
        self.walked += metres.abs();
        if self.walked >= STRIDE {
            self.walked -= STRIDE;
            self.left_foot = !self.left_foot;
            let (f, r) = (self.view.forward(), self.view.right());
            let side = if self.left_foot { -0.14 } else { 0.14 };
            let ahead = if metres >= 0.0 { 1.0 } else { 0.4 };
            let at = [
                self.view.at[0] + f[0] * ahead + r[0] * side,
                self.view.at[1] + f[1] * ahead + r[1] * side,
            ];
            self.step_at(at, ctx);
        }
    }

    /// Raindrops on the water in view: rings, and a few of them heard.
    fn rain(&mut self, dt: f32) {
        let rain = self.salt.rain();
        self.rain_due += rain * 70.0 * dt;
        let horizon = self.view.horizon();
        let mut notes = Vec::new();
        while self.rain_due >= 1.0 {
            self.rain_due -= 1.0;
            let s = [
                self.rand(),
                horizon + 0.015 + (1.0 - horizon) * self.rand().powf(0.7),
            ];
            let Some(at) = self.view.ground(s, 60.0) else {
                continue;
            };
            if !self.salt.wet(at) {
                continue;
            }
            let slope = 0.08 + 0.07 * self.rand();
            self.water.add(Ring {
                at,
                age: 0.0,
                slope,
                drop: true,
            });
            if self.rand() < 0.4 && notes.len() < 4 {
                let n = self.ring_note(at, true, 0.5);
                notes.push(n);
            }
        }
        if !notes.is_empty() {
            self.sound.play(&notes);
        }
    }

    /// The hum's function: the stretch of sky ahead, ninety degrees of it, at the hills' height.
    fn drone(&mut self) {
        if !self.painting.done {
            return;
        }
        let row = self.painting.row(0, 4.0);
        let n = row.len();
        let az = ((self.view.yaw - self.drift) / std::f32::consts::TAU + 0.5).rem_euclid(1.0);
        let c = (az * n as f32) as isize;
        let w = (n / 4) as isize;
        let seg: Vec<f32> = (-w / 2..w / 2)
            .map(|i| row[(c + i).rem_euclid(n as isize) as usize])
            .collect();
        self.sound.drone(&seg);
        self.drone_yaw = self.view.yaw;
    }

    fn uniform(&self, ctx: &Ctx) -> Uniform {
        let fb = Render::fb_size([ctx.width, ctx.height]);
        let (az, el) = (
            sky::SUN_AZ.to_radians() + self.drift,
            sky::SUN_EL.to_radians(),
        );
        let mut u = Uniform {
            cam: [self.view.at[0], self.view.at[1], self.view.yaw, EYE_M],
            view: [
                TAN_HALF,
                self.view.aspect,
                PITCH,
                self.t.rem_euclid(water::WAVE_PERIOD) as f32,
            ],
            fb: [
                fb[0] as f32,
                fb[1] as f32,
                ctx.width as f32,
                ctx.height as f32,
            ],
            sun: [
                az.sin() * el.cos(),
                el.sin(),
                az.cos() * el.cos(),
                self.drift,
            ],
            water: [
                self.salt.level(),
                (self.salt.rain() * 1.3).min(1.0),
                if self.salt.on[0] { 1.0 } else { 0.0 },
                self.water.wind,
            ],
            ..Default::default()
        };
        let dw = self.water.downwind();
        // the gusts' drift downwind at 0.9 m/s, each axis wrapped at the pattern's own period
        let drift = |d: f32| (d as f64 * 0.9 * self.t).rem_euclid(water::GUST_PERIOD) as f32;
        u.wind = [drift(dw[0]), drift(dw[1]), 0.0, self.salt.rain()];
        // the three exposures' registration: a fraction of a picture element, wandering frame to frame
        let k = (self.frame % 9973) as f32;
        let still = if self.still { 0.0 } else { 1.0 };
        u.film = [
            0.35 + 0.08 * (k * 0.37).sin() * still,
            0.12 + 0.06 * (k * 0.23).cos() * still,
            -0.28 + 0.07 * (k * 0.31 + 2.0).sin() * still,
            -0.1,
        ];
        u.film2 = [(k * still) % 997.0, RIDGE_M, SIDE, 0.0];
        u.comps = self.water.comps;
        u.waves = self.water.waves;
        u.rings = self.water.rings_uniform();
        for (o, p) in u.prints.iter_mut().zip(
            self.salt
                .prints
                .iter()
                .map(|p| [p.at[0], p.at[1], p.turn, p.age])
                .chain(std::iter::repeat([0.0, 0.0, 0.0, -1.0])),
        ) {
            *o = p;
        }
        u
    }
}

impl Toy for Uyuni {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let render = Render::new(&ctx.gpu);
        let salt = Salt::new(0x00A1_7A11);
        let mut crust = Vec::new();
        salt.texels(&mut crust);
        render.crust(&ctx.gpu, &crust);
        let mut toy = Uyuni {
            render,
            painting: Painting::new(),
            sky_sent: false,
            salt,
            water: Water::new(0x0000_517E),
            view: View {
                at: [0.0, 0.0],
                yaw: 0.0,
                aspect: (size_pt[0] / size_pt[1].max(1.0)) as f32,
            },
            sound: Sound::default(),
            finger: None,
            walked: 0.0,
            left_foot: false,
            drone_yaw: 0.0,
            rain_due: 0.0,
            crust,
            crust_in: 0,
            crust_dirty: true,
            t: 0.0,
            frame: 0,
            drift: 0.0,
            size_pt,
            still: ctx.reduce_motion,
            seed: 0x0BAD_5A17,
        };
        // it has been raining a while: the water is already covered in rings as the toy opens
        for _ in 0..45 {
            toy.water.step(1.0 / 30.0, true, 1.0);
            toy.rain(1.0 / 30.0);
        }
        toy.sound.clear();
        Ok(toy)
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if !self.painting.work(ROWS_A_SLICE) {
            return false;
        }
        if !self.sky_sent {
            self.render.sky(&ctx.gpu, &self.painting.texels);
            self.sound
                .rows(ROWS.iter().map(|&el| self.painting.row(0, el)).collect());
            self.drone();
            self.sky_sent = true;
        }
        true
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.view.aspect = (self.size_pt[0] / self.size_pt[1].max(1.0)) as f32;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        from: p,
                        last: p,
                        dragged: false,
                    });
                }
            }
            Phase::Move => {
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                if !f.dragged && (p[0] - f.from[0]).hypot(p[1] - f.from[1]) > SLOP {
                    f.dragged = true;
                }
                if f.dragged {
                    let (dx, dy) = ((p[0] - f.last[0]) as f32, (p[1] - f.last[1]) as f32);
                    f.last = p;
                    // the world held under the finger: drag it aside to turn, pull it toward you to walk on
                    self.view.yaw -= dx * TURN;
                    self.walk(dy * WALK, ctx);
                }
            }
            _ => {
                let Some(f) = self.finger.take() else {
                    return;
                };
                if f.id != e.id {
                    self.finger = Some(f);
                    return;
                }
                // a step only for a finger lifted where it went down: a cancel (the system taking the touch,
                // the sheet opening) lets it go and does nothing
                if !f.dragged && e.phase == Phase::Up {
                    let s = self.screen01(p);
                    if let Some(at) = self.view.ground(s, 80.0) {
                        self.step_at(at, ctx);
                    }
                }
            }
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.salt.squall();
        ctx.haptic();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        self.frame = self.frame.wrapping_add(1);
        if !self.still {
            self.drift = (self.drift + DRIFT * dt) % std::f32::consts::TAU;
        }
        self.salt.step(dt);
        self.water.step(dt, self.salt.on[1], self.salt.rain());
        self.rain(dt);
        let wet = (self.salt.level() / FLOOD_M).clamp(0.0, 1.0);
        self.sound.set(
            self.water.wind * wet,
            self.salt.rain(),
            wet,
            (self.salt.growing * 30.0).min(1.0),
        );
        if (self.view.yaw - self.drone_yaw).abs() > 0.12 {
            self.drone();
        }
        // the crust changes slowly: it is sent again every few frames
        if self.crust_in == 0 {
            self.salt.texels(&mut self.crust);
            self.crust_in = 4;
            self.crust_dirty = true;
        }
        self.crust_in -= 1;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.crust_dirty {
            self.render.crust(&ctx.gpu, &self.crust);
            self.crust_dirty = false;
        }
        let u = self.uniform(ctx);
        self.render.draw(&ctx.gpu, target, &u);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        let h = self.view.horizon() as f64;
        vec![
            ("near".into(), [s[0] * 0.5, s[1] * 0.86]),
            ("middle".into(), [s[0] * 0.4, s[1] * (h + 0.16)]),
            ("far".into(), [s[0] * 0.62, s[1] * (h + 0.08)]),
            ("cloud".into(), [s[0] * 0.45, s[1] * (h - 0.12)]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "A salt flat's mirror. Tap to step, drag to walk.",
            vec![
                info::Stroke::tap(0.4, [s[0] * 0.5, s[1] * 0.7]),
                info::Stroke::drag(
                    1.6,
                    1.4,
                    [s[0] * 0.5, s[1] * 0.62],
                    [s[0] * 0.5, s[1] * 0.85],
                ),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "reflection mapping",
            maker: "Jim Blinn and Martin Newell",
            place: "University of Utah, Salt Lake City",
            year: 1976,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "After rain, a few centimetres of water lie on Bolivia's Salar de Uyuni, the largest salt flat on Earth. It mirrors the sky.",
            "As it dries, salty water sinks below in sheets. Salt grows fastest above them, in ridged polygons. The rules are above.",
            "Tap to step and send rings across the sky. Drag to walk. Shake for rain.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.salt.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.salt.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Uyuni);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Texture and Reflection in Computer Generated Images", "James Blinn and Martin Newell, University of Utah, 1976", "Wrap a picture of the world round the scene and look it up along each reflected ray: a shiny surface mirrors it.").at(-111.85, 40.76)
            .see("Read the paper at Utah", "https://graphics.cs.utah.edu/teapot/Texture%20and%20Reflection%20in%20Computer%20Generated%20Images.pdf"),
        Exhibit::sound("MUSIC", "Max Mathews, Bell Labs, 1957–69", "Music written as numbers, computed sample by sample from tables of stored waves.").at(-74.40, 40.68)
            .see("See it at the Computer History Museum", "https://www.computerhistory.org/revolution/computer-graphics-music-and-art/15/222"),
        Exhibit::real("Salt polygons", "Salt flats, Lasser and others, 2023", "Salty water sinks in sheets through the ground below. The crust piles up where the sheets meet.").at(9.94, 51.54)
            .see("Read the study at arXiv", "https://arxiv.org/abs/1902.03600"),
        Exhibit::place("Salar de Uyuni", "Bolivia, 3,656 m; a mirror after rain, December to April", "Go after rain. A few centimetres of water make the largest salt flat on Earth a mirror of the sky.")
            .see("See it from space at NASA", "https://science.nasa.gov/earth/earth-observatory/a-salt-bath-in-bolivia-149502/"),
    ]
}
