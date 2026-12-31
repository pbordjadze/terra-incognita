//! The Lights (a working title): the aurora over Yellowknife, Northwest Territories, seen from the shore of
//! Great Slave Lake looking north, in a substorm (`sky.rs`): the quiet arc drifts toward the equator as the
//! magnetotail loads, brightens and breaks up at onset, races poleward and overhead into a corona as a surge
//! rolls west, and fades into patches that blink on and off. A swipe up is a gust of solar wind with its
//! field turned south (the tail loads and lets go within seconds); a finger drawn along a curtain folds it;
//! a tap sends light down the field line there.
//!
//! Played on Thomas Wilfred's Lumia (`lumia.rs`), the long way: a lamp through a turning colour record onto
//! bent, dimpled aluminium reflector strips, one a curtain, set each frame by the substorm's score
//! (`score.rs`), whose caustics fall on a frosted screen; the instrument's machinery is what is heard
//! (`sound.rs`). painting-company row 359 (batch three).

pub mod lumia;
pub mod score;
pub mod sky;
pub mod sound;
pub mod view;

use lumia::Lumia;
use score::Desk;
use sky::{Happened, Sky, Stage, PINK, RAYS, RED, RULES, STORMS};
use sound::Sound;
use toy_kit::later::Later;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Where it is: Yellowknife, Northwest Territories, on Great Slave Lake (lon, lat).
pub const PLACE: (f64, f64) = (-114.37, 62.45);

/// The shell the curtains' lower borders stand on (km), where a finger touches the sky.
const TOUCH_KM: f32 = 110.0;

struct Finger {
    id: u64,
    /// screen heights
    at: [f32; 2],
    start: [f32; 2],
    t: f64,
    t0: f64,
    ground: [f32; 2],
    travelled: f32,
}

pub struct Aurora {
    sky: Sky,
    view: View,
    /// Its pipeline compiled off the frame (about 70 ms of the opening here): `warm` waits for it.
    lumia: Later<Lumia>,
    desk: Desk,
    score: Vec<[f32; 4]>,
    sound: Sound,
    fingers: Vec<Finger>,
    size_pt: [f64; 2],
    t: f64,
    /// a burst of the lamp at an onset, fading
    flash: f32,
}

fn ease(x: f32, to: f32, dt: f32, tau: f32) -> f32 {
    x + (to - x) * (1.0 - (-dt / tau).exp())
}

impl Aurora {
    /// A point in points as screen heights.
    fn screen(&self, x: f64, y: f64) -> [f32; 2] {
        let h = self.size_pt[1].max(1.0);
        [(x / h) as f32, (y / h) as f32]
    }

    fn pan(&self, x: f32) -> f32 {
        (x / self.view.aspect * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.8
    }

    fn down(&mut self, e: &PointerEvent) {
        let at = self.screen(e.x, e.y);
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        let ground = self.view.ground(at, TOUCH_KM);
        self.fingers.retain(|f| f.id != e.id);
        if self.fingers.len() >= 5 {
            let old = self.fingers.remove(0);
            self.sky.lift(old.id);
        }
        self.fingers.push(Finger {
            id: e.id,
            at,
            start: at,
            t: e.t,
            t0: e.t,
            ground,
            travelled: 0.0,
        });
        self.sky.finger(e.id, ground, None);
        // the finger lands on a strip: higher on the screen, a shorter, tauter strip, higher
        self.sound.strike(
            (1.0 - at[1] / view::HORIZON).clamp(0.0, 1.0),
            0.7,
            self.pan(at[0]),
        );
    }

    fn moved(&mut self, e: &PointerEvent) {
        let at = self.screen(e.x, e.y);
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        let ground = self.view.ground(at, TOUCH_KM);
        let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) else {
            return;
        };
        let dt = ((e.t - f.t) as f32).max(1.0 / 120.0);
        let v = [
            (ground[0] - f.ground[0]) / dt,
            (ground[1] - f.ground[1]) / dt,
        ];
        f.travelled += ((at[0] - f.at[0]).powi(2) + (at[1] - f.at[1]).powi(2)).sqrt();
        f.at = at;
        f.t = e.t;
        f.ground = ground;
        let (id, x) = (f.id, at[0]);
        self.sky.finger(id, ground, Some(v));
        let speed = (v[0] * v[0] + v[1] * v[1]).sqrt();
        self.sound.strain((speed / 400.0).min(1.0), self.pan(x));
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        self.sky.lift(e.id);
        self.sound.strain(0.0, 0.0);
        let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
            return;
        };
        let f = self.fingers.remove(i);
        let held = (e.t - f.t0) as f32;
        // let go, the strip springs back: lower and softer than the strike, harder the further it was bent
        if f.travelled > 0.025 {
            let pitch = (0.6 - f.at[1] / view::HORIZON * 0.5).clamp(0.0, 1.0);
            self.sound
                .strike(pitch * 0.6, (0.3 + f.travelled).min(1.0), self.pan(f.at[0]));
        }
        let rise = f.start[1] - f.at[1];
        let across = (f.at[0] - f.start[0]).abs();
        if rise > 0.1 && rise > across * 1.2 && held < 0.7 {
            self.sky.gust();
            ctx.haptic();
        } else if f.travelled < 0.025 && held < 0.5 {
            let reach = 45.0 + 0.3 * (f.ground[0].hypot(f.ground[1]));
            self.sky.flare(f.ground, reach);
            ctx.haptic();
        }
    }

    /// The instrument's settings follow the sky and the switches.
    fn desk(&mut self, dt: f32) {
        let storm = self.sky.storm;
        let d = &mut self.desk;
        d.shafts += dt * 0.3 * (1.0 + 1.6 * storm);
        if d.shafts > 1000.0 {
            d.shafts -= 1000.0;
        }
        self.flash *= (-dt / 0.8).exp();
        d.lamp = 0.8 + 0.45 * storm + self.flash;
        d.warmth = (1.0 - d.lamp / 1.3).clamp(0.0, 1.0);
        let on = |b: bool| if b { 1.0 } else { 0.0 };
        d.rays = ease(d.rays, on(self.sky.on[RAYS]), dt, 0.35);
        d.red = ease(d.red, on(self.sky.on[RED]), dt, 0.3);
        d.pink = ease(d.pink, on(self.sky.on[PINK]), dt, 0.3);
    }

    fn hear(&mut self) {
        for h in std::mem::take(&mut self.sky.happened) {
            match h {
                Happened::Onset => {
                    self.flash = 0.6;
                    self.sound.click(0.0);
                    self.sound.ratchet();
                }
                Happened::Stage => self.sound.click(-0.3),
                Happened::Gust => self.sound.gust(),
                Happened::Flare(x) => self.sound.click((x / 150.0).clamp(-1.0, 1.0)),
                Happened::Blink(_) => self.sound.shutter(),
            }
        }
        let storm = self.sky.storm;
        let crackle = if self.sky.stage == Stage::Expansion || self.sky.stage == Stage::Onset {
            (storm * storm).min(1.0)
        } else {
            0.0
        };
        self.sound
            .set(1.0 + 1.6 * storm, self.desk.lamp, crackle * 0.8);
    }
}

impl Toy for Aurora {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let view = View::new((size_pt[0] / size_pt[1].max(1.0)) as f32);
        let sky = Sky::new(0x5EED_A0A0);
        let desk = Desk {
            lamp: 1.2,
            rays: 1.0,
            red: 1.0,
            pink: 1.0,
            ..Desk::default()
        };
        // (the score is one uniform; WebGL2 and OpenGL ES bind 16 KB of one, so there the toy is refused out
        // loud now, before its Later makes what would draw black)
        ctx.gpu
            .holds_uniform((score::LEN * 16) as u64, "the score")?;
        Ok(Aurora {
            sky,
            view,
            lumia: {
                let gpu = ctx.gpu.clone();
                Later::new(move || Lumia::new(&gpu))
            },
            desk,
            score: Vec::with_capacity(score::LEN),
            sound: Sound::default(),
            fingers: Vec::new(),
            size_pt,
            t: 0.0,
            flash: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.lumia.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.view = View::new((self.size_pt[0] / self.size_pt[1].max(1.0)) as f32);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => self.down(&e),
            Phase::Move => self.moved(&e),
            Phase::Up => self.up(ctx, &e),
            Phase::Cancel => {
                self.sky.lift(e.id);
                self.fingers.retain(|f| f.id != e.id);
                self.sound.strain(0.0, 0.0);
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            (dt as f32).clamp(0.0, 0.1)
        } else {
            0.0
        };
        if t.is_finite() {
            self.t = t;
        }
        self.sky.step(dt);
        self.desk(dt);
        self.hear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let light = Lumia::light_size(size);
        let forms = score::write(
            &self.sky,
            &self.view,
            &self.desk,
            self.t as f32,
            light,
            &mut self.score,
        );
        self.lumia.wait();
        if let Some(lumia) = self.lumia.get_mut() {
            lumia.draw(&ctx.gpu, target, size, &self.score, forms);
        }
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("overhead".into(), [s[0] * 0.5, s[1] * 0.2]),
            ("north".into(), [s[0] * 0.5, s[1] * 0.6]),
            ("lake".into(), [s[0] * 0.5, s[1] * 0.9]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Northern lights in a storm. Swipe up for solar wind.",
            vec![info::Stroke::drag(
                0.4,
                0.3,
                [s[0] * 0.5, s[1] * 0.72],
                [s[0] * 0.52, s[1] * 0.38],
            )],
        ))
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Lumia",
            maker: "Thomas Wilfred",
            place: "New York",
            year: 1964,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Why do the rays all seem to meet overhead? They follow Earth's magnetic field, which here points almost straight down.",
            "Oxygen glows green low and red high; in a storm, nitrogen adds a pink edge. The rules are above.",
            "Swipe up for solar wind: a storm breaks seconds later. Drag along a band to fold it. Tap the sky for a ray.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.sky.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.sky.on.get_mut(i) {
            *r = on;
        }
        if i == STORMS && on {
            // the cycle back: a gust to set it going again at once
            self.sky.gust();
        }
    }
}

toy_kit::ios_shell!(Aurora);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Lumia",
            "Thomas Wilfred (1889 to 1968), New York",
            "A lamp, a turning colour record and bent reflectors throw slow light onto a frosted screen.",
        ).at(-73.99, 40.73)
        .see("Read about Yale's restored Lumia", "https://news.yale.edu/2017/03/10/installation-once-enchanted-moma-guests-resurrected-yale-s-lumia-exhibit"),
        Exhibit::sound(
            "The machine behind the wall",
            "Lumia's motors, lamp and mercury switches",
            "Lumia made no sound. What you hear is the instrument working, driven by the sky.",
        ).at(-73.99, 40.73)
        .see("Read Yale's Lumia exhibition notes", "https://artgallery.yale.edu/sites/default/files/pr/pdf/lumia_pressrelease_final.pdf"),
        Exhibit::real(
            "Auroral arcs and substorms",
            "Geophysical Institute, University of Alaska Fairbanks",
            "Quiet arcs brighten, fold and break into rays when the solar wind loads the magnetotail and it lets go.",
        ).at(-147.82, 64.86)
        .see("Read about auroral arcs", "https://www.gi.alaska.edu/alaska-science-forum/auroral-arcs-and-bands"),
        Exhibit::place(
            "Yellowknife, Northwest Territories",
            "Clear, dark nights from autumn to spring",
            "Under the auroral oval. The Canadian Space Agency's AuroraMAX camera watches the sky here.",
        )
        .see("Read about AuroraMAX", "https://www.canada.ca/en/news/archive/2009/02/auroramax-new-project-puts-northern-lights-online.html"),
    ]
}
