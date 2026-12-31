//! Gates (a working title): the eastern ridge seen from the terrace by Bete Giyorgis, Lalibela, in
//! Ethiopia's highlands, at sunrise. Each morning the sun comes up over a different point of the ridge;
//! through the year that point walks some twenty-four degrees north of east and back to as far south,
//! quickly round the equinoxes and lingering for weeks at the solstices (`sky.rs`), past seven stones
//! that cut the ridge into six spans each way. The days go by a few seconds each, the calendar moving on
//! some days each night (`days.rs`); the highland seasons bring their weather, clouds that open and let
//! out rain, hail or wind (`weather.rs`).
//!
//! A drag moves the calendar with the sun sitting on the ridge; a hold stops the day; a tap on the sky
//! opens a cloud there.
//!
//! Drawn as Larry Jordan's collage animation: nineteenth-century steel engravings cut out, coloured by
//! hand and moved under the camera a frame at a time over a still engraved scene (`cut.rs`, `scene.rs`,
//! `engrave.wgsl`), shot on 16 mm colour reversal (`camera.rs`, `print.wgsl`); its sound a lyre, the wind
//! and the weather on a 16 mm optical track (`sound.rs`).

pub mod camera;
pub mod cut;
pub mod days;
pub mod scene;
pub mod sky;
pub mod sound;
pub mod weather;

use camera::{Camera, Light};
use cut::{hash, Stand};
use days::{Days, Tick};
use scene::Layout;
use sky::{Ridge, Year};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};
use weather::Weather;

/// Bete Giyorgis, Lalibela (lon, lat).
pub const PLACE: (f64, f64) = (39.041, 12.032);

const RULES: [&str; 3] = [
    "The Earth leans",
    "Stones mark the ridge",
    "The seasons bring weather",
];

/// A tap: quicker than this, moving less than this many points; a drag once past `DRAG_PT`.
const TAP_S: f64 = 0.3;
const TAP_PT: f64 = 12.0;
const DRAG_PT: f64 = 10.0;
const HOLD_S: f64 = 0.35;
const FINGERS: usize = 5;

struct Finger {
    id: u64,
    down: [f64; 2],
    last: [f64; 2],
    t: f64,
    travelled: f64,
    drags: bool,
}

pub struct Gates {
    ridge: Ridge,
    year: Year,
    days: Days,
    wx: Weather,
    sound: sound::Sound,
    camera: Camera,
    stand: Stand,
    at: Layout,
    ppp: f64,
    t: f64,
    steady: bool,
    fingers: Vec<Finger>,
    /// Each stone's glint (1 just passed .. 0).
    glint: [f32; sky::GATES + 1],
    events: Vec<sound::Event>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    day: f64,
    clock: f64,
}

impl Gates {
    fn layout(ctx: &Ctx) -> Layout {
        Layout::of(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    fn pan(&self, az: f64) -> f32 {
        let x = self.at.px(az, 0.0)[0];
        (x / self.at.w * 2.0 - 1.0).clamp(-1.0, 1.0)
    }

    fn held(&self) -> bool {
        self.fingers
            .iter()
            .any(|f| !f.drags && f.travelled < TAP_PT && self.t - f.t > HOLD_S)
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let ticks = std::mem::take(&mut self.days.ticks);
        for t in ticks {
            match t {
                Tick::Dawn { gate, az } => {
                    let pan = self.pan(az);
                    self.events.push(sound::Event::Dawn { gate, pan });
                }
                Tick::Stone { mark, az } => {
                    let pan = self.pan(az);
                    if let Some(g) = self.glint.get_mut(mark) {
                        *g = 1.0;
                    }
                    self.events.push(sound::Event::Stone { mark, pan });
                    ctx.feel(Haptic::Tick);
                }
            }
        }
        for e in self.wx.events.drain(..) {
            if self.events.len() < 24 {
                self.events.push(sound::Event::Weather(e));
            }
        }
        let sliding = (self.days.sliding / 8.0).clamp(0.0, 1.0) as f32;
        let gate = self.days.gate(&self.year, self.days.rise(&self.year).0);
        self.sound.tell(
            &mut self.events,
            sliding,
            gate,
            self.wx.wind,
            self.wx.rain,
            self.days.night() as f32,
        );
    }

    fn light(&self) -> Light {
        let n = self.days.night() as f32;
        let (_, alt) = self.days.sun(&self.year);
        let rise = self.days.rise(&self.year).1;
        let warm = 1.0 - ((alt - rise) / 16.0).clamp(0.0, 1.0) as f32;
        let day = [1.03, 1.0, 0.95];
        let dawn = [1.1, 0.86, 0.7];
        let night = [0.55, 0.62, 0.9];
        let mut c = [0.0; 3];
        for i in 0..3 {
            let d = day[i] + (dawn[i] - day[i]) * warm;
            c[i] = d + (night[i] - d) * n;
        }
        Light {
            lamp: [c[0], c[1], c[2], 1.0 - 0.3 * n],
        }
    }

    /// Everything on the stand for frame `d`.
    fn lay(&mut self, d: i64) {
        let at = self.at;
        let st = &mut self.stand;
        st.clear();
        let size_key = (at.w as u64) << 32 | at.h as u64;
        st.kept(0, size_key, |st| scene::back(st, &at));
        // the night's stars
        let n = self.days.night() as f32;
        if n > 0.02 {
            for i in 0..34 {
                let x = hash(i as f32, 1.0) * at.w;
                let y = hash(i as f32, 2.0) * (at.y0 - 13.0 * at.ky);
                let r = (1.6 + 2.2 * hash(i as f32, 3.0)) * at.ppp;
                scene::star(
                    st,
                    [x, y],
                    r,
                    n * (0.6 + 0.4 * hash(i as f32, 4.0)),
                    [0.95, 0.92, 0.75],
                    300.0 + i as f32,
                );
            }
        }
        // the sun, behind the ridge
        let (az, alt) = self.days.sun(&self.year);
        let c = at.px(az, alt);
        let r = 21.0 * at.ppp;
        if c[1] > -3.0 * r {
            scene::sun(st, c, r, (d as f32) * 0.004);
        }
        let season = sky::season(self.days.day);
        let stones = self.days.stones.then_some(&self.year.marks);
        let key = size_key ^ ((season as u64) << 60) ^ ((self.days.stones as u64) << 59);
        let ridge = &self.ridge;
        st.kept(1, key, |st| scene::front(st, &at, ridge, stones, season));
        // the dawns gone by, along the ridge
        for &(taz, tday) in &self.days.trail {
            let age = self.days.age(tday) as f32;
            let x = at.px(taz, 0.0)[0];
            let y = at.ridge_y(&self.ridge, x) - 7.0 * at.ppp;
            scene::star(
                st,
                [x, y],
                3.6 * at.ppp,
                0.95 * (1.0 - age).powf(0.7),
                [1.0, 0.78, 0.35],
                400.0 + (tday as f32 * 0.37).fract() * 50.0,
            );
        }
        if self.days.stones {
            for (k, &g) in self.glint.iter().enumerate() {
                if g > 0.02 {
                    let x = at.px(self.year.marks[k], 0.0)[0];
                    let y = at.ridge_y(&self.ridge, x) - 36.0 * at.ppp;
                    scene::star(
                        st,
                        [x, y],
                        (7.0 + 9.0 * g) * at.ppp,
                        g,
                        [1.0, 0.85, 0.3],
                        500.0 + k as f32,
                    );
                }
            }
        }
        scene::weather(st, &at, &self.wx, d, n);
    }
}

impl Toy for Gates {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let at = Self::layout(ctx);
        let ridge = Ridge::load();
        let year = Year::new(&ridge);
        let days = Days::new(&year);
        let mut wx = Weather::new(0x1a11_be1a);
        let mut g = Gates {
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            stand: Stand::new(ctx.ppp as f32),
            ridge,
            year,
            days,
            sound: sound::Sound::default(),
            at,
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            fingers: Vec::with_capacity(FINGERS),
            glint: [0.0; sky::GATES + 1],
            events: Vec::with_capacity(32),
            wx: Weather::new(1),
        };
        g.fit_weather(&mut wx);
        g.wx = wx;
        Ok(g)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera.resize([ctx.width, ctx.height], ctx.ppp as f32);
        let mut wx = std::mem::replace(&mut self.wx, Weather::new(1));
        self.fit_weather(&mut wx);
        self.wx = wx;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    down: [e.x, e.y],
                    last: [e.x, e.y],
                    t: self.t,
                    travelled: 0.0,
                    drags: false,
                });
            }
            Phase::Move => {
                let first = self.fingers.first().map(|f| f.id);
                let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
                    return;
                };
                f.travelled = f.travelled.max((e.x - f.down[0]).hypot(e.y - f.down[1]));
                let dx = e.x - f.last[0];
                f.last = [e.x, e.y];
                // the first finger down drags the calendar, once it has moved
                if Some(f.id) == first && f.travelled > DRAG_PT {
                    f.drags = true;
                }
                if f.drags {
                    self.days.dragging = true;
                    self.days.drag(&self.year, dx);
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.swap_remove(i);
                if !self.fingers.iter().any(|o| o.drags) {
                    self.days.dragging = false;
                }
                let quick = self.t - f.t < TAP_S && f.travelled < TAP_PT;
                if quick && e.phase == Phase::Up && !f.drags {
                    let d = self.days.day;
                    self.wx
                        .open_at(e.x as f32, e.y as f32, sky::season(d), sky::month(d));
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        let held = self.held();
        self.days.step(&self.year, dt, held);
        let d = self.days.day;
        // the weather goes on while the day is held, slowed
        let wdt = if held { dt * 0.25 } else { dt };
        self.wx.step(wdt as f32, sky::season(d), sky::month(d));
        for g in &mut self.glint {
            *g = (*g - dt as f32 / 1.6).max(0.0);
        }
        self.hear(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let _ = ctx;
        let d = (self.t * camera::HZ).floor() as i64;
        if self.camera.shot != Some(d) {
            self.lay(d);
            self.camera.load(&self.stand);
            let light = self.light();
            self.camera.shoot(d, &light, self.steady);
        }
        self.camera.show(target);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved {
            day: self.days.day,
            clock: self.days.clock,
        })
        .ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(s) = serde_json::from_str::<Saved>(saved) {
            self.days.restore(&self.year, s.day, s.clock);
            self.wx.clear();
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 || !k.is_finite() {
            return Vec::new();
        }
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let at = &self.at;
        let (az, alt) = self.days.sun(&self.year);
        let (church, _) = at.church();
        vec![
            ("sky".into(), pt([at.w * 0.3, at.y0 - 32.0 * at.ky])),
            ("high sky".into(), pt([at.w * 0.7, at.y0 - 42.0 * at.ky])),
            ("sun".into(), pt(at.px(az, alt))),
            ("ridge right".into(), pt([at.w * 0.78, at.y0 - 2.0 * at.ky])),
            ("ridge left".into(), pt([at.w * 0.22, at.y0 - 2.0 * at.ky])),
            ("church".into(), pt(church)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (right, left, sky) = (get("ridge right")?, get("ridge left")?, get("sky")?);
        Some(Demo::new(
            "Sunrise at Lalibela. Drag the year; tap the sky.",
            vec![Stroke::drag(0.3, 2.4, right, left), Stroke::tap(3.4, sky)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "From Lalibela, in Ethiopia's highlands, the sun rises over a different point of the ridge each morning.",
            "Where does it turn back? At the ends, where for weeks it hardly moves. Seven stones cut its way into six.",
            "Drag to move the year. Hold to stop the day. Tap the sky to open a cloud. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Sophie's Place",
            maker: "Larry Jordan",
            place: "San Francisco",
            year: 1986,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &[self.days.tilt, self.days.stones, self.wx.on])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.days.set_tilt(&self.year, on),
            1 => self.days.stones = on,
            2 => {
                self.wx.on = on;
                if !on {
                    self.wx.clear();
                }
            }
            _ => {}
        }
    }
}

impl Gates {
    /// The weather's screen, ground and roof, in points.
    fn fit_weather(&self, wx: &mut Weather) {
        let k = self.ppp.max(0.1) as f32;
        let at = &self.at;
        let (church, r) = at.church();
        wx.w = at.w / k;
        wx.h = at.h / k;
        wx.ground = (at.foot() - 20.0 * at.ppp) / k;
        wx.roof = [
            (church[0] - r) / k,
            (church[0] + r) / k,
            (church[1] - 0.1 * r) / k,
        ];
    }
}

toy_kit::ios_shell!(Gates);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Sophie's Place",
            "Larry Jordan, San Francisco, 1986",
            "Engravings cut out, painted by hand and moved under the camera a frame at a time, over a still engraved scene.",
        ).at(-122.42, 37.77)
        .see("Read about it at Canyon Cinema", "https://canyoncinema.com/catalog/film/?i=1296"),
        Exhibit::sound(
            "The begena",
            "The ten-string lyre of Ethiopia's highlands",
            "Its heavy gut strings buzz against leather at the bridge. Here each sunrise plucks the note of its stretch of ridge.",
        ).here()
        .see("See one at the Horniman Museum", "https://www.horniman.ac.uk/object/M5.5.65/6"),
        Exhibit::real(
            "A solar horizon calendar",
            "The thirteen towers of Chankillo, Peru, about 2,300 years old",
            "Towers on a ridge mark the sunrise from solstice to solstice: ten days apart in the middle, longer at the ends.",
        ).at(-78.24, -9.56)
        .see("Read about it in Science News", "https://www.sciencenews.org/article/perus-sunny-view"),
        Exhibit::place(
            "The rock-hewn churches of Lalibela",
            "Ethiopia; best in the dry season, October to March",
            "Bete Giyorgis is cut down into the rock in the shape of a cross. Stand by it at dawn and look east.",
        )
        .see("Plan a visit with Visit Ethiopia", "https://visitethiopia.et/space/lalibela-1"),
    ]
}
