//! The Ringing Rocks (a working title): the boulder field at Ringing Rocks Park, Upper Black Eddy,
//! Pennsylvania, seven acres of diabase boulders where about a third ring like bells under a hammer and the
//! rest go thud (why is still argued). A man in a bowler hat is up on a boulder playing the ringers round
//! him when it opens; a finger strikes any rock at once. Tap to strike, drag to run the hammer across
//! them, hold a rock to quiet it; find the singers.
//!
//! It is shot as W. K. L. Dickson and William Heise shot the first film with recorded sound for Edison's
//! Kinetoscope (the Black Maria, West Orange, New Jersey, 1894–95): a photograph cast ray by ray on
//! colour-blind film (`photo.rs`), what moves painted over it (`overlay.rs`), struck rocks shivering
//! (`develop.wgsl`), then the loop of 35 mm print seen through the peephole at forty frames a second
//! (`film.wgsl`). The recording horn stands at the frame's edge, and the sound goes into it onto a wax
//! cylinder (`sound.rs`): each boulder rings its own modes, Lamb's sphere's split by its shape (`modes.rs`).

pub mod field;
pub mod modes;
pub mod overlay;
pub mod photo;
pub mod player;
pub mod skin;
pub mod sound;
pub mod visitors;

use field::{Field, EYE};
use overlay::{Bruise, Mote, Stroke, View};
use photo::Photo;
use player::Player;
use sound::{Hit, Sound};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Ringing Rocks County Park, Bridgeton Township, Bucks County (lon, lat).
pub const PLACE: (f64, f64) = (-75.1287, 40.5615);

/// The Kinetoscope's frames a second (Dickson's 1895 book; Murch's restoration).
const FPS: f64 = 40.0;
/// The loop: a 50 ft band of 16 frames a foot (frames).
const LOOP: f64 = 800.0;

pub const RULES: [&str; 3] = ["Free to ring", "Steel hammer", "Chipped in tune"];

/// The most chips and specks of dust in the air at once.
const MOTES: usize = 192;

/// A rock ringing now, for the shiver: which, how far it moves at first (cast px), when, how long.
#[derive(Clone, Copy, Debug)]
struct Ringing {
    rock: usize,
    amp: f32,
    t: f64,
    tau: f32,
}

/// A finger on the field: its id, the rock under it, when it came down, where it last was.
struct Finger {
    id: u64,
    rock: Option<usize>,
    at: f64,
    last: [f64; 2],
    last_t: f64,
    damped: bool,
}

pub struct RingingRocks {
    field: Field,
    photo: Photo,
    /// the cast, on the GPU, and how many of its rows are up
    photo_tex: wgpu::Texture,
    uploaded: u32,
    painter: Painter,
    sheet: Layer,
    develop: Backdrop,
    film: Backdrop,
    player: Player,
    visitors: visitors::Visitors,
    sound: Sound,
    on: [bool; 3],
    fingers: Vec<Finger>,
    ringing: Vec<Ringing>,
    motes: Vec<Mote>,
    strokes: Vec<Stroke>,
    bruises: Vec<Bruise>,
    /// when a reader last struck (sim s): the man rests while you play
    played: f64,
    /// far up the field, other visitors' hammers: the next (s)
    far_next: f64,
    rng: field::Rng,
    t: f64,
    /// the film frame on the sheet, and whether something new must be drawn before the next
    frame: i64,
    drawn: Option<i64>,
    fresh: bool,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

const DEVELOP: &str = include_str!("develop.wgsl");
const FILM: &str = include_str!("film.wgsl");

/// The cast's size for a screen: about two fifths of its pixels across, at most 560 wide.
pub fn cast_size(size: [u32; 2]) -> [u32; 2] {
    let w = ((size[0] as f32 * 0.42).round() as u32).clamp(8, 560);
    let h = ((w as f32 * size[1] as f32 / size[0].max(1) as f32).round() as u32).clamp(8, 1400);
    [w, h]
}

fn photo_texture(gpu: &toy_kit::Gpu, size: [u32; 2]) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ringingrocks cast"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl RingingRocks {
    fn aspect(&self) -> f32 {
        self.size[0] as f32 / self.size[1].max(1) as f32
    }

    fn view(&self) -> View {
        View {
            size: [self.size[0] as f32, self.size[1] as f32],
            aspect: self.aspect(),
        }
    }

    /// The rock under a point on the screen (points), and where on it (world), by the cast's own record
    /// of which rock each pixel shows; a little search round it for a finger in a gap.
    fn rock_at(&self, x: f64, y: f64) -> Option<(usize, [f32; 3], [f32; 3])> {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let (u, v) = ((x * self.ppp / w) as f32, (y * self.ppp / h) as f32);
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
            return None;
        }
        let [cw, ch] = self.photo.size;
        let (cx, cy) = ((u * cw as f32) as i32, (v * ch as f32) as i32);
        let id_at = |px: i32, py: i32| -> u32 {
            if px < 0 || py < 0 || px >= cw as i32 || py >= ch as i32 {
                return 0;
            }
            let i = (py as usize * cw as usize + px as usize) * 4;
            self.photo
                .px
                .get(i + 1)
                .map_or(0, |&lo| lo as u32 + 256 * self.photo.px[i + 2] as u32)
        };
        let mut id = id_at(cx, cy);
        let mut r = 1;
        while id == 0 && r <= 6 {
            for (dx, dy) in [(r, 0), (-r, 0), (0, r), (0, -r)] {
                if id == 0 {
                    id = id_at(cx + dx, cy + dy);
                }
            }
            r += 1;
        }
        // before the cast reaches this row: ask the rocks themselves
        let eye = [0.0, EYE, 0.0];
        let d = Field::ray(u, v, self.aspect());
        let k = if id > 0 {
            id as usize - 1
        } else {
            self.field.first(eye, d)?.0
        };
        let rock = &self.field.rocks[k];
        let t = Field::hit(rock, eye, d).map_or_else(
            || {
                // a near miss: the point of its skin nearest the ray
                let oc = [rock.c[0], rock.c[1] - EYE, rock.c[2]];
                field::dot(oc, d)
            },
            |h| h.0,
        );
        let p = [d[0] * t, EYE + d[1] * t, d[2] * t];
        let local = field::norm(Field::local(rock, p));
        Some((k, p, local))
    }

    /// Strikes rock `k` at `p` (world), on its skin at `local`: the sound at once, then the picture.
    fn strike(&mut self, k: usize, p: [f32; 3], local: [f32; 3], vel: f32, reader: bool) {
        let r = self.field.rocks[k];
        let rings = r.ringer && self.on[0];
        let steel = self.on[1];
        let freq = if self.on[2] { r.tuned } else { r.raw };
        let v = self.view();
        let (q, s) = v.at(p).unwrap_or(([0.0, 0.0], 100.0));
        let near = (5.0 / r.c[2].max(2.0)).clamp(0.25, 1.0).sqrt();
        self.sound.hit(Hit::Rock {
            id: k as u32,
            seed: r.seed,
            freq,
            odd: r.odd,
            ring: rings,
            vel,
            pan: q[0] / v.size[0].max(1.0) * 2.0 - 1.0,
            near,
            at: local,
            steel,
        });
        if rings {
            // the shiver in the cast's pixels, and how long the rock rings
            let amp = (2.2 + 1.6 * vel) * (s / 120.0).clamp(0.6, 1.6);
            self.ringing.retain(|g| g.rock != k);
            if self.ringing.len() >= 12 {
                self.ringing.remove(0);
            }
            self.ringing.push(Ringing {
                rock: k,
                amp,
                t: self.t,
                tau: 1.5 * (1000.0 / freq).powf(0.85),
            });
            if steel && self.bruises.len() < 160 {
                self.bruises.push(Bruise {
                    p,
                    size: 0.012 + 0.012 * vel,
                });
            }
        }
        // chips of rind from steel on a ringer, a puff of dust from a dead one or a mallet
        let n = if rings && steel { 9 } else { 10 };
        for i in 0..n {
            // a dead rock's blow knocks its dust out low and wide; a ringer's throws chips up
            let (a, sp) = if rings {
                (self.rng.range(-2.6, -0.5), self.rng.range(0.6, 1.6) * s)
            } else {
                (self.rng.range(-3.3, 0.2), self.rng.range(0.25, 0.9) * s)
            };
            let dust = !(rings && steel) || i == 0;
            if self.motes.len() < MOTES - 24 {
                self.motes.push(Mote {
                    p: q,
                    v: [a.cos() * sp, a.sin() * sp],
                    age: 0.0,
                    life: if dust && !rings {
                        1.6
                    } else if dust {
                        1.1
                    } else {
                        0.5
                    },
                    size: if dust {
                        0.06 * s + 3.0
                    } else {
                        0.012 * s + 1.5
                    },
                    dust,
                });
            }
        }
        if reader {
            self.played = self.t;
            if self.strokes.len() >= 8 {
                self.strokes.remove(0);
            }
            self.strokes.push(Stroke {
                at: q,
                t: self.t,
                scale: s,
                steel,
                rings,
            });
        }
        self.fresh = true;
    }

    /// The cast's new rows onto the GPU.
    fn upload(&mut self, ctx: &Ctx) {
        let done = if self.photo.done() {
            self.photo.size[1]
        } else {
            self.photo.rows()
        };
        if done <= self.uploaded {
            return;
        }
        let w = self.photo.size[0];
        let (r0, r1) = (self.uploaded, done);
        let bytes = &self.photo.px[(r0 * w * 4) as usize..(r1 * w * 4) as usize];
        ctx.gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.photo_tex,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: r0, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(r1 - r0),
            },
            wgpu::Extent3d {
                width: w,
                height: r1 - r0,
                depth_or_array_layers: 1,
            },
        );
        self.uploaded = done;
        self.fresh = true;
    }

    /// The sheet for this film frame: the photograph with its shivers, then what moves.
    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let mut p = [0.0f32; 8];
        let mut live: Vec<(f32, usize)> = self
            .ringing
            .iter()
            .map(|g| {
                let age = (self.t - g.t) as f32;
                (g.amp * (-age / (g.tau * 0.6)).exp(), g.rock)
            })
            .filter(|(a, _)| *a > 0.25)
            .collect();
        live.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (i, (a, k)) in live.iter().take(4).enumerate() {
            p[i * 2] = (*k + 1) as f32;
            p[i * 2 + 1] = if self.still { a.min(0.6) } else { *a };
        }
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p,
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.develop
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.size, &params);
        let v = self.view();
        overlay::bruises(&mut self.painter, &v, &self.bruises);
        visitors::draw(&mut self.painter, &v, &self.field, &self.visitors, self.t);
        overlay::man(
            &mut self.painter,
            &v,
            &self.field,
            &self.player,
            self.t,
            self.on[1],
        );
        overlay::motes(&mut self.painter, &self.motes);
        for k in &self.strokes {
            overlay::stroke(&mut self.painter, &v, k, self.t);
        }
        overlay::horn(&mut self.painter, &v);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// A ringing rock shakes dust and flakes of lichen off its top edge as long as it rings: specks falling
    /// down its sides, so a singer is seen singing all through its ring, and a dead rock never does.
    fn sift(&mut self, dt: f32) {
        if self.still {
            return;
        }
        let v = self.view();
        for i in 0..self.ringing.len() {
            let g = self.ringing[i];
            let age = (self.t - g.t) as f32;
            let amp = g.amp * (-age / (g.tau * 0.8)).exp();
            let n = amp * dt * 28.0;
            let mut count = n.floor() as usize + (self.rng.f() < n.fract()) as usize;
            while count > 0 && self.motes.len() < MOTES {
                count -= 1;
                let r = self.field.rocks[g.rock];
                let th = self.rng.range(0.0, std::f32::consts::TAU);
                let (a, b) = (th.cos() * r.r[0] * 0.92, th.sin() * r.r[2] * 0.92);
                let (sn, cs) = (r.cs[0], r.cs[1]);
                let p = [
                    r.c[0] + cs * a + sn * b,
                    r.c[1] + r.r[1] * 0.45,
                    r.c[2] - sn * a + cs * b,
                ];
                if let Some((q, sc)) = v.at(p) {
                    self.motes.push(Mote {
                        p: q,
                        v: [
                            self.rng.range(-0.1, 0.1) * sc,
                            self.rng.range(0.0, 0.2) * sc,
                        ],
                        age: 0.0,
                        life: 0.8,
                        size: 0.012 * sc + 1.4,
                        dust: false,
                    });
                }
            }
        }
    }

    /// A ringer near the bottom of the screen (points), for the plans and the demo.
    fn ringer_pt(&self, ring: bool) -> [f64; 2] {
        let v = self.view();
        let mut best: Option<([f32; 2], f32)> = None;
        for r in &self.field.rocks {
            if r.ringer != ring || !(3.0..6.5).contains(&r.c[2]) || r.c[0].abs() > 1.6 {
                continue;
            }
            if let Some((q, _)) = v.at([r.c[0], r.c[1] + r.r[1] * 0.85, r.c[2]]) {
                if q[1] > v.size[1] * 0.97 {
                    continue;
                }
                // is it this rock the cast shows there?
                let pt = [q[0] as f64 / self.ppp, q[1] as f64 / self.ppp];
                let here = self.rock_at(pt[0], pt[1]).map(|h| h.0);
                let k = self.field.rocks.iter().position(|x| std::ptr::eq(x, r));
                if here == k && best.is_none_or(|b| r.r[0] > b.1) {
                    best = Some((q, r.r[0]));
                }
            }
        }
        let q = best.map_or([v.size[0] * 0.5, v.size[1] * 0.75], |b| b.0);
        [q[0] as f64 / self.ppp, q[1] as f64 / self.ppp]
    }
}

impl Toy for RingingRocks {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let field = Field::new();
        let cs = cast_size(size);
        let photo = Photo::new(&field, cs);
        let photo_tex = photo_texture(&ctx.gpu, cs);
        let view = photo_tex.create_view(&Default::default());
        let develop = Backdrop::textured(&ctx.gpu, "ringingrocks develop", DEVELOP, &view);
        let sheet = Layer::new(&ctx.gpu, size);
        let film = Backdrop::textured(&ctx.gpu, "ringingrocks film", FILM, &sheet.view);
        let player = Player::new(&field);
        let visitors = visitors::Visitors::new(&field);
        Ok(RingingRocks {
            field,
            photo,
            photo_tex,
            uploaded: 0,
            painter: Painter::new(&ctx.gpu),
            sheet,
            develop,
            film,
            player,
            visitors,
            sound: Sound::default(),
            on: [true; 3],
            fingers: Vec::with_capacity(10),
            ringing: Vec::with_capacity(12),
            motes: Vec::with_capacity(MOTES),
            strokes: Vec::with_capacity(8),
            bruises: Vec::with_capacity(160),
            played: -100.0,
            far_next: 2.5,
            rng: field::Rng(0x0060_1890),
            t: 0.0,
            frame: 0,
            drawn: None,
            fresh: true,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        if !self.photo.done() {
            self.photo.slice(&self.field);
            self.upload(ctx);
            return false;
        }
        self.upload(ctx);
        self.develop.ready() && self.film.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        let cs = cast_size(self.size);
        self.photo.restart(cs);
        self.photo_tex = photo_texture(&ctx.gpu, cs);
        self.uploaded = 0;
        let view = self.photo_tex.create_view(&Default::default());
        self.develop = Backdrop::textured(&ctx.gpu, "ringingrocks develop", DEVELOP, &view);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.film = Backdrop::textured(&ctx.gpu, "ringingrocks film", FILM, &self.sheet.view);
        self.drawn = None;
        self.strokes.clear();
        self.motes.clear();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= 10 {
                    return;
                }
                let hit = self.rock_at(e.x, e.y);
                if let Some((k, p, l)) = hit {
                    self.strike(k, p, l, 0.8, true);
                    ctx.haptic();
                }
                self.fingers.push(Finger {
                    id: e.id,
                    rock: hit.map(|h| h.0),
                    at: e.t,
                    last: [e.x, e.y],
                    last_t: e.t,
                    damped: false,
                });
            }
            Phase::Move => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let (last, last_t, was) = {
                    let f = &self.fingers[i];
                    (f.last, f.last_t, f.rock)
                };
                let d = ((e.x - last[0]).powi(2) + (e.y - last[1]).powi(2)).sqrt();
                if d < 3.0 {
                    return;
                }
                let speed = d / (e.t - last_t).max(1e-3);
                let hit = self.rock_at(e.x, e.y);
                let now = hit.map(|h| h.0);
                if now.is_some() && now != was {
                    // run across them: each new rock struck as the hammer passes, harder the faster
                    let (k, p, l) = hit.unwrap_or((0, [0.0; 3], [0.0, 1.0, 0.0]));
                    let vel = (0.35 + speed as f32 / 1800.0).clamp(0.35, 1.0);
                    self.strike(k, p, l, vel, true);
                    let f = &mut self.fingers[i];
                    f.rock = now;
                    f.at = e.t;
                    f.damped = false;
                }
                let f = &mut self.fingers[i];
                f.last = [e.x, e.y];
                f.last_t = e.t;
            }
            Phase::Up | Phase::Cancel => {
                self.fingers.retain(|f| f.id != e.id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        if !self.photo.done() {
            // after a resize: the cast goes on, a small slice a frame
            self.photo.slice_of(&self.field, photo::WORK / 3);
            self.upload(ctx);
        }
        // a finger held still on a ringing rock lays a hand on it: it stops ringing
        for i in 0..self.fingers.len() {
            let f = &self.fingers[i];
            if !f.damped && t - f.at > 0.35 {
                if let Some(k) = f.rock {
                    self.sound.hit(Hit::Damp { id: k as u32 });
                    self.ringing.retain(|g| g.rock != k);
                    self.fresh = true;
                }
                self.fingers[i].damped = true;
            }
        }
        if !self.fingers.is_empty() {
            self.played = t;
        }
        let quiet = t - self.played < 5.0;
        if let Some((k, vel)) = self.player.run(&self.field, t, quiet) {
            let r = self.field.rocks[k];
            let p = [r.c[0] - 0.15, r.c[1] + r.r[1] * 0.8, r.c[2] - r.r[2] * 0.3];
            let l = field::norm(Field::local(&r, p));
            self.strike(k, p, l, vel, false);
        }
        // far up the field, someone else tries their rock now and then
        if t > self.far_next && !self.visitors.v.is_empty() {
            self.far_next = t + self.rng.range(2.0, 6.0) as f64;
            let n = self.visitors.v.len();
            let i = (self.rng.f() * n as f32) as usize % n;
            self.visitors.v[i].struck = t;
            let k = self.visitors.v[i].target;
            let r = self.field.rocks[k];
            self.sound.hit(Hit::Rock {
                id: k as u32,
                seed: r.seed,
                freq: if self.on[2] { r.tuned } else { r.raw },
                odd: r.odd,
                ring: self.on[0] && r.ringer,
                vel: 0.6,
                pan: 0.0,
                near: (4.0 / r.c[2]).clamp(0.12, 0.3),
                at: [0.0, 1.0, 0.0],
                steel: self.on[1],
            });
            self.fresh = true;
        }
        let dt = dt.clamp(0.0, 0.1) as f32;
        for m in &mut self.motes {
            m.age += dt;
            m.v[1] += 900.0 * dt * if m.dust { 0.05 } else { 1.0 };
            m.p[0] += m.v[0] * dt;
            m.p[1] += m.v[1] * dt;
            if m.dust {
                m.v[0] *= 1.0 - 3.0 * dt;
                m.v[1] *= 1.0 - 3.0 * dt;
            }
        }
        self.motes.retain(|m| m.age < m.life);
        self.sift(dt);
        self.strokes.retain(|k| t - k.t < 0.4);
        self.ringing.retain(|g| ((t - g.t) as f32) < g.tau * 4.0);
        let frame = (t * if self.still { FPS / 4.0 } else { FPS }).floor() as i64;
        if frame != self.frame {
            self.frame = frame;
            self.fresh = true;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.fresh || self.drawn.is_none() {
            self.draw_sheet(ctx);
            self.drawn = Some(self.frame);
            self.fresh = false;
        }
        let f = self.frame as f64;
        let in_loop = f.rem_euclid(LOOP);
        let mut r = field::Rng(field::hash(self.frame as u32 ^ 0x6A7E));
        let k = if self.still { 0.0 } else { 1.0 };
        let weave = [r.range(-0.6, 0.6) * k, r.range(-0.9, 0.9) * k];
        // the exposure breathes: the Kinetograph's shutter and the printer's light were never even, so the
        // print drifts lighter and darker over a second or two and a little frame to frame (kept slow and
        // small: a flicker, never a flash)
        let drift = 0.035 * (f * 0.13).sin() + 0.02 * (f * 0.051 + 1.3).sin();
        let density = 1.0 + (drift as f32 + 0.015 * r.range(-1.0, 1.0)) * k;
        // the splice crosses over the first frames of the loop
        let splice = if in_loop < 3.0 && k > 0.0 {
            1.0 - in_loop / 3.0
        } else {
            0.0
        };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0] * self.ppp as f32,
                weave[1] * self.ppp as f32,
                in_loop as f32,
                density,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                splice as f32,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.film
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {} {} {}",
            self.on[0] as u8, self.on[1] as u8, self.on[2] as u8, self.player.on
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u32> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();
        if v.len() == 4 {
            for i in 0..3 {
                self.on[i] = v[i] != 0;
            }
            self.player.on = (v[3] as usize).min(self.player.stands.len() - 1);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view();
        let mut out = vec![
            ("ringer".to_string(), self.ringer_pt(true)),
            ("thud".to_string(), self.ringer_pt(false)),
        ];
        let f = overlay::feet(&self.field, &self.player, self.t);
        if let Some((q, _)) = v.at(f) {
            out.push((
                "man".to_string(),
                [q[0] as f64 / self.ppp, q[1] as f64 / self.ppp],
            ));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.ringer_pt(true);
        let b = self.ringer_pt(false);
        Some(info::Demo::new(
            "Strike the boulders. Which ones ring?",
            vec![
                info::Stroke::tap(0.5, b),
                info::Stroke::tap(1.3, a),
                info::Stroke::tap(2.2, a),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Ringing Rocks Park in Pennsylvania, about a third of the boulders ring like bells under a hammer. The rest go thud.",
            "Why? No one is sure: stress locked in the stone, perhaps, and each must rest free on the rocks below it.",
            "Tap a rock to strike it. Drag to run the hammer across them. Hold one to quiet it.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Dickson Experimental Sound Film",
            maker: "W. K. L. Dickson",
            place: "West Orange, New Jersey",
            year: 1894,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
            self.fresh = true;
        }
    }
}

/// The museum card: every link fetched first (SOURCES.md).
fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Dickson Experimental Sound Film",
            "W. K. L. Dickson and William Heise, the Black Maria, West Orange, 1894–95",
            "The first film with its sound recorded live: Dickson plays a violin into a horn. Shot at about 40 frames a second for the Kinetoscope.",
        )
        .see(
            "Read about it",
            "https://en.wikipedia.org/wiki/The_Dickson_Experimental_Sound_Film",
        ),
        Exhibit::sound(
            "Brown wax cylinders",
            "Edison's phonographs, 1890s",
            "Sound gathered by a horn and cut by a stylus into soft wax, about two minutes at 120 turns a minute.",
        )
        .see(
            "Listen at the UCSB Cylinder Audio Archive",
            "https://cylinders.library.ucsb.edu/",
        ),
        Exhibit::real(
            "What makes a rock ring",
            "Richard Faas, Lafayette College, 1965, and still argued",
            "A struck rock's own tones lie too low to hear; together they make the ring. A boulder wedged tight can't ring at all.",
        )
        .see(
            "Read about it at WITF",
            "https://www.witf.org/2026/02/04/the-science-and-mystery-of-pennsylvanias-ringing-rocks/",
        ),
        Exhibit::place(
            "Ringing Rocks Park, Upper Black Eddy, Pennsylvania",
            "Bucks County, near the Delaware River",
            "Bring your own hammer, and protect your eyes. High Falls is five minutes' walk from the boulders.",
        )
        .see("Visit the park's page", "https://buckscounty.gov/1166/Ringing-Rocks-Park"),
    ]
}

toy_kit::ios_shell!(RingingRocks);
