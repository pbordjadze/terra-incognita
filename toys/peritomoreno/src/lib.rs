//! Perito Moreno (a working title): the glacier's front where it has pushed across Lago Argentino onto the
//! Península de Magallanes and cut the Brazo Rico off from the rest of the lake. The dammed arm rises; the
//! water forced under the ice melts a tunnel through it faster than the ice can squeeze it shut, the arm
//! pours out, and the roof over the tunnel comes down. The glacier goes on advancing and closes the gap
//! again (`dam.rs`, after Chinni and Warren, 2004). It opens mid-outburst, the tunnel roaring. A finger drags
//! the far water higher, or taps the ice and a block comes off.
//!
//! It is made as Luis Bras made *Bongo Rock* (Rosario, 1969), without a camera: each frame of fogged black
//! film scratched through with a record player's needle, washed clear with bleach where it needs light, and
//! coloured with transparent inks (`needle.rs`, `scene.rs`), made anew for every frame and projected
//! (`projector.wgsl`). The sound is on the strip and on the table (`sound.rs`).

pub mod dam;
pub mod needle;
pub mod scene;
pub mod sound;
pub mod water;

use dam::{Dam, Event, ARCH_X, ICE};
use needle::{Frame, Hand};
use scene::{Look, Pose, K, SHORE_X, WATER_Y};
use sound::{Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the front by the Península de Magallanes' walkways (lon, lat).
pub const PLACE: (f64, f64) = (-73.03, -50.47);

/// Frames scratched a second (every one by hand: 9,000 of them for Bongo Rock's five minutes), and
/// projected.
const FRAMES: f64 = 24.0;
/// The film's texels a screen pixel: the frame is small and the needle coarse.
const FILM: f64 = 0.5;

/// The most splashes drawn at once (a roof's slabs land in a second or two).
const SPLASHES: usize = 32;

const PROJECTOR: &str = include_str!("projector.wgsl");

/// A finger: where it came down (design points), when, and whether it has dragged.
struct Hold {
    id: u64,
    from: [f64; 2],
    last: [f64; 2],
    at: f64,
    moved: bool,
}

pub struct PeritoMoreno {
    dam: Dam,
    sound: Sound,
    painter: Painter,
    film: Layer,
    half: [u32; 2],
    projector: Backdrop,
    pose: Pose,
    drawn: Option<i64>,
    frame: i64,
    splashes: Vec<[f64; 3]>,
    hold: Option<Hold>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the pencil's next knock (s), and which end
    knock_at: f64,
    /// knocks so far, to crack the ice on some of them
    creaks: u32,
    point: bool,
}

fn film_size(size: [u32; 2]) -> [u32; 2] {
    let w = ((size[0] as f64 * FILM).ceil() as u32).clamp(1, 4096);
    let h = ((size[1] as f64 * FILM).ceil() as u32).clamp(1, 8192);
    [w, h]
}

/// The film's texture: the two halves side by side with a gap between.
fn film_texture(half: [u32; 2]) -> [u32; 2] {
    [half[0] * 2 + needle::PAD as u32, half[1]]
}

impl PeritoMoreno {
    fn frame_of(&self) -> Frame {
        Frame::new(self.half, FILM * self.ppp)
    }

    /// A screen point (points) in the design's points.
    fn design_of(&self, x: f64, y: f64) -> [f64; 2] {
        let f = self.frame_of();
        let tx = [
            x * self.ppp * self.half[0] as f64 / self.size[0] as f64,
            y * self.ppp * self.half[1] as f64 / self.size[1] as f64,
        ];
        f.design(tx)
    }

    /// A design point on screen (points).
    fn screen_of(&self, d: [f64; 2]) -> [f64; 2] {
        let f = self.frame_of();
        let t = f.tx(d);
        [
            t[0] / (self.ppp * self.half[0] as f64 / self.size[0] as f64),
            t[1] / (self.ppp * self.half[1] as f64 / self.size[1] as f64),
        ]
    }

    fn pose_now(&self) -> Pose {
        let d = &self.dam;
        Pose {
            t: self.t,
            head: d.head,
            surge: d.surge,
            front: d.front,
            arch: d.arch,
            half: d.half,
            pillar: d.pillar,
            moved: d.moved,
            flow: d.flow,
            moving: d.on[2],
            fell: d.since_fall,
            blocks: d.blocks.clone(),
            splashes: self.splashes.clone(),
        }
    }

    fn scratch_frame(&mut self, ctx: &mut Ctx, n: i64) {
        let f = self.frame_of();
        let seed = if self.still { 7 } else { n as u64 };
        let mut hand = Hand::new(&mut self.painter, f, seed, self.still);
        scene::draw(&mut hand, &self.pose);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.film.view,
            self.film.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// What the sim did this step, heard and felt.
    fn hear(&mut self, ctx: &mut Ctx) {
        let pan_of = |x: f64| ((SHORE_X + x * K) / 195.0 - 1.0).clamp(-1.0, 1.0) as f32;
        for e in std::mem::take(&mut self.dam.events) {
            match e {
                Event::Block { x, size, .. } => self.sound.hit(Hit::Crack {
                    size: size as f32,
                    pan: pan_of(x),
                }),
                Event::Splash { x, size } => {
                    self.sound.hit(Hit::Splash {
                        size: size as f32,
                        pan: pan_of(x),
                    });
                    if self.splashes.len() >= SPLASHES {
                        self.splashes.remove(0);
                    }
                    self.splashes.push([SHORE_X + x * K, size, 0.0]);
                }
                Event::Collapse { .. } => {
                    // the roof cracking: its slabs' splashes and the surge follow as they land
                    self.sound.hit(Hit::Fall);
                    ctx.haptic();
                }
                Event::Closed | Event::Breakthrough => self.sound.hit(Hit::Knock {
                    point: false,
                    vel: 1.0,
                }),
            }
        }
    }

    /// The pencil knocking: slow while the dam holds, quicker as the roof thins.
    fn creak(&mut self) {
        let d = &self.dam;
        let rate = if !d.closed() {
            0.35
        } else if d.arch > 3.0 {
            let thin = ((26.0 - d.roof()) / 20.0).clamp(0.0, 1.0);
            0.8 + 7.0 * thin * thin
        } else {
            0.9 + 3.0 * d.head / dam::HEAD_MAX
        };
        if self.t >= self.knock_at {
            self.point = !self.point;
            self.sound.hit(Hit::Knock {
                point: self.point,
                vel: 0.55,
            });
            // while the dam is shut the ice also cracks under the load, now and then, more as it rises
            self.creaks = self.creaks.wrapping_add(1);
            if d.closed() && d.arch < 3.0 && self.creaks.is_multiple_of(3) {
                let size = 1.5 + 3.0 * (d.head / dam::HEAD_MAX) as f32;
                let pan = scene::hash(self.t) as f32 * 1.2 - 0.9;
                self.sound.hit(Hit::Crack { size, pan });
            }
            self.knock_at = self.t + 1.0 / rate;
        }
    }

    /// A tap: on the ice, a block comes off there; elsewhere the nearest ice at that height.
    fn tap(&mut self, ctx: &mut Ctx, d: [f64; 2]) {
        let look_pose = self.pose_now();
        let look = Look::new(&look_pose);
        let on_ice = look.in_ice(d) || look.in_body(d);
        let edge = if self.dam.closed() {
            SHORE_X
        } else {
            SHORE_X + self.dam.front * K
        };
        let x = if on_ice { d[0] } else { d[0].min(edge - 10.0) };
        let wx = (x - SHORE_X) / K;
        let wy = ((WATER_Y - d[1]) / K).clamp(4.0, ICE);
        self.dam.knock(wx, wy);
        self.sound.hit(Hit::Knock {
            point: true,
            vel: 1.0,
        });
        ctx.haptic();
    }
}

impl Toy for PeritoMoreno {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.projector.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let half = film_size(size);
        let film = Layer::new(&ctx.gpu, film_texture(half));
        let projector =
            Backdrop::textured(&ctx.gpu, "peritomoreno projector", PROJECTOR, &film.view);
        Ok(PeritoMoreno {
            dam: Dam::new(),
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            film,
            half,
            projector,
            pose: Pose::default(),
            drawn: None,
            frame: 0,
            splashes: Vec::with_capacity(SPLASHES),
            hold: None,
            t: 0.0,
            size,
            ppp: ctx.ppp.max(0.5),
            still: ctx.reduce_motion,
            knock_at: 0.3,
            creaks: 0,
            point: false,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.5);
        self.half = film_size(self.size);
        self.film = Layer::new(&ctx.gpu, film_texture(self.half));
        self.projector = Backdrop::textured(
            &ctx.gpu,
            "peritomoreno projector",
            PROJECTOR,
            &self.film.view,
        );
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let d = self.design_of(e.x, e.y);
        if !d[0].is_finite() || !d[1].is_finite() {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.hold.is_none() {
                    self.hold = Some(Hold {
                        id: e.id,
                        from: d,
                        last: d,
                        at: e.t,
                        moved: false,
                    });
                }
            }
            Phase::Move => {
                if let Some(h) = self.hold.as_mut().filter(|h| h.id == e.id) {
                    if !h.moved && ((d[0] - h.from[0]).hypot(d[1] - h.from[1])) > 8.0 {
                        h.moved = true;
                    }
                    if h.moved {
                        // the far water follows the finger up (a metre for each LIFT points), never down:
                        // only the dam lets it go
                        let up = (h.last[1] - d[1]) / scene::LIFT;
                        if up > 0.0 {
                            self.dam.head = (self.dam.head + up).min(dam::HEAD_MAX);
                        }
                    }
                    h.last = d;
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(h) = self.hold.take() {
                    if h.id != e.id {
                        self.hold = Some(h);
                        return;
                    }
                    if !h.moved && e.phase == Phase::Up && e.t - h.at < 0.6 {
                        self.tap(ctx, h.from);
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = t;
        // a long step (back from the background) is run in pieces, so the sequence keeps its order
        let mut left = dt;
        while left > 0.0 {
            let s = left.min(1.0 / 30.0);
            self.dam.run(s);
            left -= s;
        }
        self.hear(ctx);
        self.creak();
        for s in &mut self.splashes {
            s[2] += dt;
        }
        self.splashes.retain(|s| s[2] < 3.0);
        let mut roar = (self.dam.flow / 12_000.0).sqrt().min(1.0);
        if !self.dam.closed() {
            // the river down the open channel: loud while the gap is wide, quieter as it closes
            roar = roar.max(0.78 + 0.22 * (self.dam.gap() / 50.0).min(1.0));
        }
        let tone = if self.dam.closed() {
            0.5 + 0.5 * (self.dam.head / 26.0).min(1.0)
        } else {
            0.15
        };
        // the groan of the shut dam, handing over to the roar as the tunnel opens
        let press = if self.dam.closed() {
            let opening = ((self.dam.arch - 3.0) / 12.0).clamp(0.0, 1.0);
            (0.65 + 0.35 * (self.dam.head / 24.0).min(1.0)) * (1.0 - opening)
        } else {
            0.0
        };
        self.sound.levels(self.dam.head, roar, tone, press);
        let rate = if self.still { FRAMES / 4.0 } else { FRAMES };
        let n = (t * rate).floor() as i64;
        if n != self.frame || self.drawn.is_none() {
            self.frame = n;
            self.pose = self.pose_now();
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.frame) {
            let n = self.frame;
            self.scratch_frame(ctx, n);
            self.drawn = Some(n);
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let mut r = needle::Rng::new(e as u64 ^ 0x5EED);
        let weave = [
            r.signed() * 1.6 * self.ppp * k,
            r.signed() * 1.2 * self.ppp * k,
        ];
        let flicker = 1.0 + 0.09 * r.signed() * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                (e % 100_000.0) as f32,
                flicker as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                // where the ink half starts, and one half's width, as parts of the texture's width
                ((self.half[0] as f64 + needle::PAD) / self.film.size[0] as f64) as f32,
                (self.half[0] as f64 / self.film.size[0] as f64) as f32,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.projector
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn paused(&mut self) {
        self.hold = None;
    }

    fn save(&self) -> Option<String> {
        let d = &self.dam;
        Some(format!("{} {} {} {}", d.head, d.front, d.arch, d.pillar))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if v.len() == 4 {
            self.dam.set(v[0], v[1], v[2], v[3]);
            self.drawn = None;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let ax = SHORE_X + ARCH_X * K;
        vec![
            ("ice".into(), self.screen_of([120.0, 470.0])),
            ("roof".into(), self.screen_of([ax, 425.0])),
            ("lake".into(), self.screen_of([330.0, 392.0])),
            ("water".into(), self.screen_of([160.0, 720.0])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.screen_of([330.0, 400.0]);
        let b = self.screen_of([330.0, 350.0]);
        let ice = self.screen_of([150.0, 470.0]);
        let roof = self.screen_of([SHORE_X + ARCH_X * K, 425.0]);
        Some(info::Demo::new(
            "A glacier's dam. Drag the far water up, tap ice.",
            vec![
                info::Stroke::drag(0.4, 1.2, a, b),
                info::Stroke::tap(2.0, ice),
                info::Stroke::tap(2.7, roof),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "The Perito Moreno glacier pushes across the lake onto the shore and cuts off an arm of it. The arm rises behind it, 10 to 26 metres in different years.",
            "What breaks the dam? The water. Running under the ice it melts a tunnel faster than the ice squeezes it shut, the arm pours out, and the roof comes down.",
            "The rules are above. Drag the far water up. Tap the ice.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Bongo Rock",
            maker: "Luis Bras",
            place: "Rosario",
            year: 1969,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&dam::RULES, &self.dam.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.dam.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(PeritoMoreno);

/// The museum card's labels (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Bongo Rock",
            "Luis Bras, Rosario, 1969",
            "No camera: 9,000 frames of fogged film scratched by hand with a record player's needle.",
        ).at(-60.64, -32.95)
        .see("Read about it", "https://es.wikipedia.org/wiki/Luis_Bras"),
        Exhibit::sound(
            "Toc, toc, toc...",
            "Luis Bras, Rosario, 1965",
            "Scratched and painted on film in time with one sound: a pencil knocking on a table.",
        ).at(-60.64, -32.95)
        .see(
            "Read about it",
            "https://lumiererosario.gob.ar/web/100-anos-de-luis-bras-cortometrajes-historieta/",
        ),
        Exhibit::real(
            "The 2004 outburst flood at Glaciar Perito Moreno",
            "Guillermo Chinni and Charles Warren, Journal of Glaciology, 2004",
            "In 2004 the arm rose 10.5 m before water broke a tunnel through the dam; its roof came down at 19:10 on 14 March.",
        ).here()
        .see("Read the paper", "https://doi.org/10.3189/172756504781829792"),
        Exhibit::place(
            "Glaciar Perito Moreno, Santa Cruz, Argentina",
            "Los Glaciares National Park, 80 km from El Calafate",
            "Walkways on the Península de Magallanes face the front.",
        )
        .see(
            "See the walkways' map",
            "https://argentina.gob.ar/sites/default/files/2019/06/mapa_pasarelas_-_el_calafate_2024.pdf",
        ),
    ]
}
