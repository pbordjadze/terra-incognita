//! Huddle (a working title): emperor penguins on the sea ice of Atka Bay in a winter wind, seen from
//! above. The ones on the windward edge get cold, peel off, walk round and press in again on the lee
//! side, so the huddle turns over and creeps downwind; now and then a wave of small steps runs through
//! it. A finger drawn across the ice turns the wind; a touch on a penguin starts a wave.
//!
//! `flock.rs` is the penguins (their rules), `ice.wgsl` the ice and the light, `sound.rs` and
//! `plate.rs` the huddle read as an ANS plate. Everything runs at `PACE` times the real speed.

pub mod flock;
pub mod plate;
pub mod printer;
pub mod sound;
pub mod stand;

#[cfg(test)]
mod finger_tests;

use flock::Huddle as Flock;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Penguins in the huddle.
const N: usize = 480;
/// Points a metre on screen, and how many times the real pace the huddle moves.
const PT_PER_M: f64 = 300.0;
const PACE: f32 = 4.0;
/// Seconds (real, before `PACE`) the huddle has already stood when the toy opens.
const PREWARM_S: f32 = 50.0;
/// The step the huddle runs ahead by (`Toy::warm`), seconds.
const RUN_AHEAD_DT: f32 = 0.5;
/// A penguin's shadow on the ice, metres (along x west and y south, the way it falls): the sun a few
/// degrees up in the north.
const SHADOW: [f32; 2] = [0.6, 1.3];
/// How far south of the huddle's middle the camera aims (m): the birds stand up from their feet, so
/// this sets the huddle in the glass's middle, not above it.
const LIFT: f32 = 0.7;
/// Half a standing bird's height on the glass (points): a finger on its body.
/// A standing bird's height on the glass (points), feet to crown.
const BODY_PT: f64 = PT_PER_M * stand::RISE as f64;
/// The day's wind, metres a second (the paper's days ran to 8.3 m/s).
const WIND: f32 = 7.0;
/// Snowflakes blowing over the scene.
const FLAKES: usize = 260;

struct Touch {
    id: u64,
    from: [f64; 2],
    last: [f64; 2],
    tl: f64,
    dragging: bool,
}

pub struct Huddle {
    flock: Flock,
    ice: Backdrop,
    painter: Painter,
    /// the printout the huddle is shown as (`printer`)
    film: toy_kit::film::Film,
    reduce_motion: bool,
    ears: std::sync::Arc<sound::Ears>,
    plate: plate::Plate,
    /// A finger's scratch on the plate: where (pt), and since when.
    scratch: Option<([f64; 2], f64)>,
    /// the world point (metres) at the screen's middle
    eye: [f32; 2],
    flakes: Vec<[f32; 3]>,
    /// the birds far to near (scratch for the drawing)
    order: Vec<usize>,
    touch: Option<Touch>,
    t: f64,
    size_pt: [f64; 2],
    calls_owed: f32,
    /// Steps still to run ahead before it is shown (`Toy::warm`).
    run_ahead: usize,
}

impl Huddle {
    fn to_screen(&self, p: [f32; 2]) -> [f64; 2] {
        [
            self.size_pt[0] * 0.5 + (p[0] - self.eye[0]) as f64 * PT_PER_M,
            self.size_pt[1] * 0.5 + (p[1] - self.eye[1]) as f64 * PT_PER_M * stand::TILT as f64,
        ]
    }

    /// What the sound hears, after a step: the plate read under its line, and the finger's scratch.
    fn hear(&mut self, dt: f32) {
        let wind = (self.flock.gust / (2.0 * WIND)).clamp(0.0, 1.0);
        let screen: Vec<[f64; 2]> = self
            .flock
            .birds
            .iter()
            .map(|b| self.to_screen(b.p))
            .collect();
        self.plate
            .read(screen.into_iter(), self.size_pt, dt, wind, &self.ears);
        // a held finger is read again each time the line passes it
        if let Some((q, since)) = self.scratch {
            let x = self.plate.at as f64 * self.size_pt[0];
            let on = self.t - since < 0.4 || (q[0] - x).abs() < plate::LINE_PT * 2.0;
            self.ears.scratch.set(if on { 1.0 } else { 0.0 });
        } else {
            self.ears.scratch.set(0.0);
        }
    }

    /// The bird drawn under screen point `q`: the nearest (drawn last) whose figure, from just above its
    /// feet to its crown and its body's width either side, holds the point; many overlap from this low.
    fn bird_under(&self, q: [f64; 2]) -> Option<usize> {
        let half = 0.2 * PT_PER_M;
        let mut best: Option<(f32, usize)> = None;
        for (i, b) in self.flock.birds.iter().enumerate() {
            let g = self.to_screen(b.p);
            let up = g[1] - q[1];
            if (g[0] - q[0]).abs() <= half
                && (0.1 * BODY_PT..=1.05 * BODY_PT).contains(&up)
                && best.is_none_or(|(y, _)| b.p[1] > y)
            {
                best = Some((b.p[1], i));
            }
        }
        best.map(|(_, i)| i)
    }

    fn touch_up(&mut self, ctx: &mut Ctx, q: [f64; 2]) {
        self.scratch = None;
        let Some(t) = self.touch.take() else {
            return;
        };
        if t.dragging {
            return;
        }
        if let Some(i) = self.bird_under(q) {
            self.flock.nudge(i);
            self.ears
                .call_step
                .set(plate::step_of(q[1], self.size_pt[1]));
            self.ears.calls.add(1.0);
            ctx.haptic();
        }
    }

    fn paint_penguins(&mut self, k: f32) {
        let view = stand::View {
            eye: self.eye,
            size: self.size_pt,
            s: PT_PER_M as f32,
            k,
        };
        stand::paint(
            &mut self.painter,
            &self.flock.birds,
            &view,
            SHADOW,
            &mut self.order,
        );
    }

    fn paint_snow(&mut self, k: f32) {
        let w = self.flock.wind;
        let len = 0.08 + 0.03 * self.flock.gust;
        for fl in &self.flakes {
            let a = self.to_screen([fl[0], fl[1]]);
            let b = self.to_screen([fl[0] + w[0] * len, fl[1] + w[1] * len]);
            let p = |q: [f64; 2]| [(q[0] as f32) * k, (q[1] as f32) * k];
            self.painter.line(
                p(a),
                p(b),
                0.7 * k * fl[2],
                0.8,
                [1.0, 1.0, 1.0, 0.75 * fl[2]],
            );
        }
    }

    fn blow_flakes(&mut self, dt: f32) {
        let w = self.flock.wind;
        let v = 0.7 * self.flock.gust;
        let half = [
            (self.size_pt[0] / PT_PER_M * 0.5) as f32 + 0.3,
            (self.size_pt[1] / (PT_PER_M * stand::TILT as f64) * 0.5) as f32 + 0.3,
        ];
        let eye = self.eye;
        for (i, fl) in self.flakes.iter_mut().enumerate() {
            let wob = ((self.t as f32) * 3.0 + i as f32).sin() * 0.3;
            fl[0] += (w[0] * v - w[1] * wob) * dt * fl[2];
            fl[1] += (w[1] * v + w[0] * wob) * dt * fl[2];
            for a in 0..2 {
                let rel = fl[a] - eye[a];
                if rel > half[a] {
                    fl[a] -= 2.0 * half[a];
                } else if rel < -half[a] {
                    fl[a] += 2.0 * half[a];
                }
            }
        }
    }
}

impl Huddle {
    /// A slice of the run ahead the toy opens on; true once it is done.
    fn run_ahead_part(&mut self, _ctx: &mut Ctx) -> bool {
        if self.run_ahead == 0 {
            return true;
        }
        self.flock.step(RUN_AHEAD_DT);
        self.run_ahead -= 1;
        if self.run_ahead > 0 {
            return false;
        }
        // the eye on the huddle, the snow round it
        let (c, _) = self.flock.middle();
        self.eye = [c[0], c[1] - LIFT];
        let mut seed = 0x1234_5678u32;
        let mut r = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let pts = self.size_pt;
        let span = [
            (pts[0] / PT_PER_M) as f32,
            (pts[1] / (PT_PER_M * stand::TILT as f64)) as f32,
        ];
        self.flakes = (0..FLAKES)
            .map(|_| {
                [
                    c[0] + (r() - 0.5) * span[0],
                    c[1] + (r() - 0.5) * span[1],
                    0.4 + 0.8 * r(),
                ]
            })
            .collect();
        true
    }
}

impl Toy for Huddle {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let gpu = &ctx.gpu;
        // the wind off the ice cap to the south, blowing north and a little west; the camera stands on
        // the huddle's north side looking south, so down the glass is north and right is west, and the
        // birds, their backs to the wind, face it
        let flock = Flock::new(N, [0.35, 0.94], 0x5EA1_CE01);
        let (c, _) = flock.middle();
        let pts = ctx.points();
        Ok(Huddle {
            flock,
            ice: Backdrop::new(gpu, "huddle-ice", include_str!("ice.wgsl")),
            painter: Painter::new(gpu),
            film: printer::new(gpu, [ctx.width, ctx.height]),
            reduce_motion: ctx.reduce_motion,
            ears: Default::default(),
            plate: Default::default(),
            scratch: None,
            eye: c,
            flakes: Vec::new(),
            order: Vec::with_capacity(N),
            touch: None,
            t: 0.0,
            size_pt: pts,
            calls_owed: 0.0,
            run_ahead: (PREWARM_S * PACE / RUN_AHEAD_DT) as usize,
        })
    }

    // (its ice's and its film's pipelines are made on threads of their own: toy_kit::backdrop, film)
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        let ready = self.ice.ready() & self.film.ready();
        self.run_ahead_part(ctx) && ready
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.film.resize(&ctx.gpu, [ctx.width, ctx.height]);
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let q = [e.x, e.y];
        match e.phase {
            // one finger at a time: a second laid down while the first is held neither takes over its
            // gust nor its scratch
            Phase::Down if self.touch.as_ref().is_some_and(|t| t.id != e.id) => {}
            Phase::Down => {
                // a scratch through the plate's mastic, heard at once
                self.scratch = Some((q, self.t));
                self.ears
                    .scratch_step
                    .set(plate::step_of(q[1], self.size_pt[1]));
                self.ears.scratch.set(1.0);
                self.touch = Some(Touch {
                    id: e.id,
                    from: q,
                    last: q,
                    tl: self.t,
                    dragging: false,
                });
            }
            Phase::Move => {
                let Some(t) = self.touch.as_mut().filter(|t| t.id == e.id) else {
                    return;
                };
                let d = [q[0] - t.from[0], q[1] - t.from[1]];
                if (d[0] * d[0] + d[1] * d[1]).sqrt() > 14.0 {
                    t.dragging = true;
                }
                if t.dragging {
                    // the wind blows the way the finger goes, as hard as it goes
                    let step = [q[0] - t.last[0], q[1] - t.last[1]];
                    let l = (step[0] * step[0] + step[1] * step[1]).sqrt();
                    if l > 2.0 {
                        let secs = (self.t - t.tl).max(1.0 / 120.0);
                        let speed = (l / secs / 45.0) as f32;
                        // on the ice: the glass's depth is the ice's shortened by the camera's tilt
                        let dir = [d[0] as f32, d[1] as f32 / stand::TILT];
                        let g = self.flock.gust;
                        self.flock.blow(dir, g + (speed - g) * 0.3);
                        t.last = q;
                        t.tl = self.t;
                    }
                }
            }
            _ => {
                if self.touch.as_ref().is_some_and(|t| t.id == e.id) {
                    self.touch_up(ctx, q);
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt as f32;
        // in steps no longer than a tenth of a second of the huddle's time
        let sim = dt * PACE;
        let n = (sim / 0.1).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.flock.step(sim / n as f32);
            // a call now and then as one presses back in
            for p in std::mem::take(&mut self.flock.joined) {
                self.calls_owed += 0.35;
                if self.calls_owed >= 1.0 {
                    self.calls_owed -= 1.0;
                    // heard only from a bird on the screen, at its height
                    let q = self.to_screen(p);
                    if (0.0..=self.size_pt[1]).contains(&q[1]) {
                        self.ears
                            .call_step
                            .set(plate::step_of(q[1], self.size_pt[1]));
                        self.ears.calls.add(1.0);
                    }
                }
            }
        }
        // the view drifts with the huddle
        let (c, _) = self.flock.middle();
        let k = (dt * 0.25).min(1.0);
        self.eye[0] += (c[0] - self.eye[0]) * k;
        self.eye[1] += (c[1] - LIFT - self.eye[1]) * k;
        self.blow_flakes(dt);
        self.hear(dt);
        // a gust the finger raised dies back to the day's wind; its direction stays
        if self.touch.is_none() {
            self.flock.gust += (WIND - self.flock.gust) * (dt * 0.08).min(1.0);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let gpu = &ctx.gpu;
        let k = ctx.ppp as f32;
        let size = [ctx.width, ctx.height];
        let (c, r) = self.flock.middle();
        self.reduce_motion = ctx.reduce_motion;
        // a new sheet twelve times a second, each photographed twice
        let Some(d) = self.film.next(gpu, out, self.t) else {
            return;
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let target = &self.film.scene.clone();
        let w = self.flock.wind;
        self.ice.render(
            gpu,
            &mut enc,
            target,
            size,
            &BackdropParams {
                time: self.t as f32,
                scale: (PT_PER_M * ctx.ppp) as f32,
                center: self.eye,
                p: [w[0], w[1], self.flock.gust, 0.8, c[0], c[1], r, 0.0],
            },
        );
        self.paint_penguins(k);
        self.paint_snow(k);
        self.painter.render(gpu, &mut enc, target, size, None);
        self.film
            .read(gpu, &mut enc, d, printer::values(self.reduce_motion));
        self.film.film(&mut enc, out);
        gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (c, r) = self.flock.middle();
        let w = self.flock.wind;
        vec![
            ("middle".to_string(), self.to_screen(c)),
            (
                "windward".to_string(),
                self.to_screen([c[0] - w[0] * r * 0.8, c[1] - w[1] * r * 0.8]),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Penguins in a blizzard. Drag to turn the wind.",
            vec![info::Stroke::drag(
                0.4,
                1.2,
                [s[0] * 0.15, s[1] * 0.80],
                [s[0] * 0.85, s[1] * 0.70],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Kitty",
            maker: "Nikolai Konstantinov and his team",
            place: "Moscow State University",
            year: 1968,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "Kitty",
                "Nikolai Konstantinov and his team, Moscow State University, 1968",
                "A cat's walk solved on a BESM-4 and printed in characters, frame by frame.",
            )
            .see(
                "Read about it at Animatsiya",
                "https://www.animatsiya.net/film.php?filmid=617",
            ),
            Exhibit::sound(
                "The ANS synthesizer",
                "Yevgeny Murzin, Moscow, 1958",
                "Tones scratched through black mastic on a glass plate, read by light and photocells: 720 pure tones.",
            )
            .see("Read about it at 120 Years of Electronic Music", "https://120years.net/the-ans-synthesisereugeniy-murzinsoviet-union1958-2/"),
            Exhibit::real(
                "The emperor penguin huddle",
                "Zitterbart, Fabry and others, Atka Bay, Antarctica, 2011",
                "Every 30 to 60 seconds a wave of small steps runs through the packed huddle.",
            )
            .see(
                "Read the study",
                "https://pmc.ncbi.nlm.nih.gov/articles/PMC3106014/",
            ),
            Exhibit::place(
                "Atka Bay, Antarctica",
                "The polar winter, May to August",
                "A research site beside Germany's Neumayer III station. Only its crew and cameras see the winter huddles.",
            )
            .see("See the station and its webcam", "https://www.awi.de/en/fleet-stations/stations/neumayer-station-iii.html"),
        ]
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "In the Antarctic winter, emperor penguins on Atka Bay's sea ice huddle against the wind.",
            "No one leads, yet the huddle turns over and creeps downwind. The rule is above: switch it off.",
            "Drag to turn the wind. Touch a penguin to start a wave of steps.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&flock::RULES, &self.flock.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.flock.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Huddle);
