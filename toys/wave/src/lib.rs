//! The Wave (a working title): Estadio Azteca in Mexico City at night, 87,000 people, every one a
//! phone held up as a light. Draw a finger along the stands and the people under it stand up; if
//! enough do, a wave runs round the bowl at twenty seats a second, a roar following it. Too few, and
//! it fizzles. Two waves that meet wipe each other out, and the crowd tires: after a lap or two a
//! wave thins, dims and dies, and a second close behind the first never gets going.
//!
//! `crowd.rs` is the people (Farkas, Helbing & Vicsek's excitable-medium model), `bowl.rs` the
//! stadium and the camera, `bowl.wgsl` the stands and pitch, `city.wgsl` the city round it,
//! `sound.rs` the crowd; `beflix.rs` draws it all as a 1963 Bell Labs film.

pub mod beflix;
pub mod bowl;
pub mod crowd;
pub mod sound;

use crowd::{Crowd, U, V};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use wgpu::util::DeviceExt;

/// The model's steps a second: so a wave runs about 20 seats a second (the paper's 12 m/s).
const TICK_HZ: f64 = 28.0;
/// How many seats round a finger stand up when it touches.
const REACH: f32 = 2.8;
/// Seats round where a finger is first set down that stand (a dozen or so: alone, almost never enough).
const TAP_REACH: f32 = 1.7;
/// Seconds between a group somewhere trying to start one on its own, while none is running (nearly
/// all fail).
const TRY_S: [f32; 2] = [10.0, 30.0];
/// The standing in a section of the bowl that mean the crest has reached it (a finger's few are fewer).
const CREST: u32 = 150;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    eye: [f32; 3],
    tilt: f32,
    size: [f32; 2],
    f: f32,
    time: f32,
    grid: [f32; 2],
    ppp: f32,
    yaw: f32,
}

pub struct Wave {
    crowd: Crowd,
    city: Backdrop,
    /// The stands' pipeline, made on a thread of its own while the toy opens (`Later`).
    pipeline: toy_kit::later::Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    ubuf: wgpu::Buffer,
    tex: wgpu::Texture,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
    texels: Vec<u8>,
    /// each person's own light: 0 none .. 255 bright, and its colour
    lights: Vec<[u8; 2]>,
    acc: f64,
    t: f64,
    next_try: f64,
    size_pt: [f64; 2],
    ppp: f64,
    /// a finger's last seat, so a drag stands up everyone along its path
    last: Vec<(u64, [f32; 2])>,
    ears: std::sync::Arc<sound::Ears>,
    /// for the sound: each section of the bowl that has sounded its note since the crest last left it,
    /// the notes handed over, how many stood a moment ago, and how fast that grows
    sounded: [bool; sound::SECTIONS],
    notes: u32,
    was: f32,
    growth: f32,
    reduce_motion: bool,
    film: toy_kit::film::Film,
    /// Ticks of the opening's wave still to run ahead before it is shown (`Toy::warm`).
    run_ahead: usize,
}

impl Wave {
    /// The stadium as it was drawn before the film: the city, the stands and the pitch, into `target`.
    fn draw_scene(
        &mut self,
        ctx: &Ctx,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
    ) {
        let gpu = &ctx.gpu;
        let frac = self.acc as f32;
        for (i, l) in self.lights.iter().enumerate() {
            let up = self.crowd.height(i, frac);
            self.texels[i * 4..i * 4 + 4].copy_from_slice(&[(up * 255.0) as u8, l[0], l[1], 255]);
        }
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(U as u32 * 4),
                rows_per_image: Some(V as u32),
            },
            wgpu::Extent3d {
                width: U as u32,
                height: V as u32,
                depth_or_array_layers: 1,
            },
        );
        let cam = self.camera();
        let u = Uniform {
            eye: cam.eye,
            tilt: cam.tilt,
            size: cam.size,
            f: cam.f,
            time: self.t as f32,
            grid: [U as f32, V as f32],
            ppp: ctx.ppp as f32,
            yaw: cam.yaw,
        };
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let out = bowl::DEPTH * V as f32 + 12.0;
        self.city.render(
            gpu,
            enc,
            target,
            [ctx.width, ctx.height],
            &BackdropParams {
                time: self.t as f32,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    cam.f,
                    cam.tilt,
                    cam.eye[1],
                    cam.eye[2],
                    bowl::HALF[0] + out,
                    bowl::HALF[1] + out,
                    cam.eye[0],
                    cam.yaw,
                ],
            },
        );
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bowl"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(self.pipeline.wait());
            rp.set_bind_group(0, &self.bind, &[]);
            rp.set_vertex_buffer(0, self.vbuf.slice(..));
            rp.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..self.count, 0, 0..1);
        }
    }

    fn camera(&self) -> bowl::Camera {
        bowl::Camera::new(
            [
                (self.size_pt[0] * self.ppp) as f32,
                (self.size_pt[1] * self.ppp) as f32,
            ],
            self.t,
            self.reduce_motion,
        )
    }

    /// The seat under a point on screen (points), if it is on the stands.
    fn seat_at(&self, q: [f64; 2]) -> Option<[f32; 2]> {
        let cam = self.camera();
        let target = [(q[0] * self.ppp) as f32, (q[1] * self.ppp) as f32];
        let near = |u: f32, v: f32| -> f32 {
            cam.project(bowl::seat(u, v)).map_or(f32::MAX, |(s, _)| {
                (s[0] - target[0]).powi(2) + (s[1] - target[1]).powi(2)
            })
        };
        let mut best = (f32::MAX, [0.0f32; 2]);
        for v in (0..V).step_by(2) {
            for u in (0..U).step_by(6) {
                let d = near(u as f32 + 0.5, v as f32 + 0.5);
                if d < best.0 {
                    best = (d, [u as f32 + 0.5, v as f32 + 0.5]);
                }
            }
        }
        // refine round the best
        let c = best.1;
        for dv in -2..=2 {
            for du in -6..=6 {
                let (u, v) = (
                    c[0] + du as f32,
                    (c[1] + dv as f32).clamp(0.5, V as f32 - 0.5),
                );
                let d = near(u, v);
                if d < best.0 {
                    best = (d, [u.rem_euclid(U as f32), v]);
                }
            }
        }
        // on the stands only: within a few seats' size of the nearest
        let pts_per_seat = 6.0 * self.ppp as f32;
        (best.0.sqrt() < pts_per_seat * 2.0).then_some(best.1)
    }

    fn touch(&mut self, ctx: &mut Ctx, id: u64, q: [f64; 2]) {
        let Some(s) = self.seat_at(q) else {
            return;
        };
        let last = self.last.iter().find(|l| l.0 == id).map(|l| l.1);
        let from = last.unwrap_or(s);
        // a finger set down stands only the few under it (too few, alone, to start one); drawn along
        // the stands, it stands everyone it passes
        let reach = if last.is_some() { REACH } else { TAP_REACH };
        if last.is_none() {
            self.crowd.new_group();
        }
        // everyone along the way from the last seat to this one
        let mut du = s[0] - from[0];
        if du > U as f32 * 0.5 {
            du -= U as f32;
        } else if du < -(U as f32) * 0.5 {
            du += U as f32;
        }
        let dv = s[1] - from[1];
        let n = ((du.abs().max(dv.abs()) / (REACH * 0.8)).ceil() as usize).max(1);
        let mut stood = 0;
        for k in 1..=n {
            let f = k as f32 / n as f32;
            stood += self.crowd.stand(from[0] + du * f, from[1] + dv * f, reach);
        }
        if stood > 0 {
            ctx.haptic();
            // heard at once: the section under the finger sounds its note, as loud as the few who stood
            // (once as it comes into each section; the crest arriving there later sounds it again)
            let section = |u: f32| (u as usize * sound::SECTIONS / U) % sound::SECTIONS;
            let k = section(s[0]);
            if last.is_none() || section(from[0]) != k {
                self.sounded[k] = true;
                self.note(k, (0.25 + stood as f32 / 60.0).min(0.8));
            }
        }
        self.last.retain(|l| l.0 != id);
        self.last.push((id, s));
    }

    /// Hands the sound a note from section `k` of the bowl.
    fn note(&mut self, k: usize, amp: f32) {
        let cam = self.camera();
        let u = (k as f32 + 0.5) * U as f32 / sound::SECTIONS as f32;
        let (pan, amp) = match cam.project(bowl::seat(u, V as f32 * 0.5)) {
            Some((p, _)) => ((p[0] / cam.size[0] * 2.0 - 1.0).clamp(-1.0, 1.0), amp),
            // round the far side, out of sight: heard from the middle, softer
            None => (0.0, amp * 0.6),
        };
        let n = &self.ears.notes[self.notes as usize % sound::NOTES];
        n.section.set(k as f32);
        n.pan.set(pan);
        n.amp.set(amp);
        self.notes = self.notes.wrapping_add(1);
        // released: the note's numbers are seen before its count
        self.ears
            .written
            .store(self.notes, std::sync::atomic::Ordering::Release);
    }

    /// What the sound hears: where the standing people are, left to right and how near; how fast they
    /// grow; and a note from each section of the bowl the crest has just reached.
    fn hear(&mut self, dt: f32) {
        let mut count = [0u32; sound::SECTIONS];
        for v in 0..V {
            for u in 0..U {
                if Crowd::is_active(self.crowd.stage[v * U + u]) {
                    count[u * sound::SECTIONS / U] += 1;
                }
            }
        }
        // the crest reaches a section when a good many in it stand; it has left when few do
        let full = (U / sound::SECTIONS * V) as f32 * 0.7;
        let young = (self.crowd.active as f32 / 900.0).min(1.0);
        for (k, &c) in count.iter().enumerate() {
            if !self.sounded[k] && c >= CREST {
                self.sounded[k] = true;
                self.note(
                    k,
                    (0.35 + 0.65 * (c as f32 / full).min(1.0)) * (0.5 + 0.5 * young),
                );
            } else if self.sounded[k] && c < CREST / 3 {
                self.sounded[k] = false;
            }
        }
        let now = (self.crowd.active as f32 + 30.0).ln();
        if dt > 0.0 && self.was > 0.0 {
            let g = (now - self.was) / dt;
            self.growth += (g - self.growth) * (dt / 0.6).min(1.0);
        }
        self.was = now;
        let cam = self.camera();
        let (mut x, mut y, mut n) = (0.0f32, 0.0f32, 0.0f32);
        for v in (0..V).step_by(6) {
            for u in (0..U).step_by(8) {
                if Crowd::is_active(self.crowd.stage[v * U + u]) {
                    if let Some((p, _)) = cam.project(bowl::seat(u as f32, v as f32)) {
                        x += p[0] / cam.size[0] * 2.0 - 1.0;
                        y += p[1] / cam.size[1];
                        n += 1.0;
                    }
                }
            }
        }
        let e = &self.ears;
        e.standing.set(self.crowd.active as f32 / (U * V) as f32);
        e.growth.set(self.growth);
        if n == 0.0 {
            e.pan.set(0.0);
            e.near.set(0.5);
        } else {
            e.pan.set(x / n);
            e.near.set((y / n).clamp(0.0, 1.0));
        }
    }
}

impl Wave {
    /// A slice of the run ahead the toy opens on; true once it is done.
    fn run_ahead_part(&mut self, _ctx: &mut Ctx) -> bool {
        for _ in 0..8 {
            if self.run_ahead == 0 {
                break;
            }
            self.crowd.tick();
            self.run_ahead -= 1;
        }
        self.run_ahead == 0
    }
}

impl Toy for Wave {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let gpu = &ctx.gpu;
        let mut crowd = Crowd::new(0x0_1986_A2EC);
        let lights: Vec<[u8; 2]> = (0..U * V)
            .map(|_| {
                let has = crowd.rand();
                let col = crowd.rand();
                // most hold up a light; some don't
                let l = if has < 0.6 {
                    120.0 + 135.0 * crowd.rand()
                } else {
                    6.0
                };
                [l as u8, (col * col * 255.0) as u8]
            })
            .collect();
        // a wave already on its way, about to come down the near side at the camera (a swipe there starts one ahead
        // of it; one behind it would meet a crowd that has only just sat down, and fizzle)
        crowd.new_group();
        crowd.stand(U as f32 * 0.10, V as f32 * 0.5, 6.0);
        let (verts, idx) = bowl::mesh();
        let vbuf = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("bowl"),
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let ibuf = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("bowl-idx"),
                contents: bytemuck::cast_slice(&idx),
                usage: wgpu::BufferUsages::INDEX,
            });
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("seats"),
            size: wgpu::Extent3d {
                width: U as u32,
                height: V as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("bowl-u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (pipeline, bind) = pipeline(gpu, &ubuf, &tex);
        Ok(Wave {
            crowd,
            city: Backdrop::new(gpu, "wave-city", include_str!("city.wgsl")),
            pipeline,
            bind,
            ubuf,
            tex,
            vbuf,
            ibuf,
            count: idx.len() as u32,
            texels: vec![0; U * V * 4],
            lights,
            acc: 0.0,
            t: 0.0,
            next_try: 5.0,
            size_pt: ctx.points(),
            ppp: ctx.ppp,
            last: Vec::new(),
            ears: Default::default(),
            sounded: [false; sound::SECTIONS],
            notes: 0,
            was: 0.0,
            growth: 0.0,
            reduce_motion: ctx.reduce_motion,
            film: beflix::new(gpu, [ctx.width, ctx.height]),
            run_ahead: (TICK_HZ * 9.5) as usize,
        })
    }

    // (its city's, its stands' and its film's pipelines are made on threads of their own: toy_kit::backdrop,
    // film, `Later`)
    fn warm(&mut self, ctx: &mut Ctx) -> bool {
        let ready = self.city.ready() & self.pipeline.ready() & self.film.ready();
        self.run_ahead_part(ctx) && ready
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
        self.ppp = ctx.ppp;
        self.film.resize(&ctx.gpu, [ctx.width, ctx.height]);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down | Phase::Move => self.touch(ctx, e.id, [e.x, e.y]),
            _ => self.last.retain(|l| l.0 != e.id),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.acc += dt * TICK_HZ;
        while self.acc >= 1.0 {
            self.acc -= 1.0;
            self.crowd.tick();
        }
        if t > self.next_try {
            let r = self.crowd.rand();
            self.next_try = t + (TRY_S[0] + (TRY_S[1] - TRY_S[0]) * r) as f64;
            if self.crowd.active == 0 {
                self.crowd.somebody_tries();
            }
        }
        self.hear(dt as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        // a new drawing twelve times a second, each shot twice, as the films were
        if let Some(d) = self.film.due(self.t) {
            let scene = self.film.scene.clone();
            self.draw_scene(ctx, &mut enc, &scene);
            self.film
                .read(&ctx.gpu, &mut enc, d, beflix::values(d, self.reduce_motion));
        }
        self.film.film(&mut enc, target);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let cam = self.camera();
        let mut v = Vec::new();
        for (name, u, row) in [
            ("near", U as f32 * 0.25, 30.0),
            ("far", U as f32 * 0.75, 30.0),
            ("side", U as f32 * 0.06, 30.0),
        ] {
            if let Some((p, _)) = cam.project(bowl::seat(u, row)) {
                v.push((
                    name.to_string(),
                    [p[0] as f64 / self.ppp, p[1] as f64 / self.ppp],
                ));
            }
        }
        v
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let near = a
            .iter()
            .find(|x| x.0 == "near")
            .map_or([200.0, 700.0], |x| x.1);
        Some(info::Demo::new(
            "A stadium at night. Swipe along the stands to start a wave.",
            vec![info::Stroke::drag(
                0.4,
                0.9,
                [near[0] - 80.0, near[1] + 4.0],
                [near[0] + 60.0, near[1] - 4.0],
            )],
        ))
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(toy_kit::info::Style {
            name: "BEFLIX",
            maker: "Ken Knowlton",
            place: "Bell Labs, New Jersey",
            year: 1963,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A Mexican wave in Estadio Azteca. How many does it take to start one?",
            "A few dozen, standing at once. After a lap or two people tire of it, and it dies.",
            "Each person follows the three rules above: switch one off. Swipe along the stands to start one.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&crowd::RULES, &self.crowd.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.crowd.on.get_mut(i) {
            *o = on;
        }
    }
}

fn pipeline(
    gpu: &toy_kit::Gpu,
    ubuf: &wgpu::Buffer,
    tex: &wgpu::Texture,
) -> (toy_kit::later::Later<wgpu::RenderPipeline>, wgpu::BindGroup) {
    let bgl = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bowl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
    let view = tex.create_view(&Default::default());
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bowl"),
        layout: &bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&view),
            },
        ],
    });
    let (gpu, bgl) = (gpu.clone(), bgl.clone());
    let pipeline = toy_kit::later::Later::new(move || {
        let shader = gpu.shader("bowl", include_str!("bowl.wgsl"));
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("bowl"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });
        gpu.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("bowl"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<bowl::Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2],
                    })],
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
    });
    (pipeline, bind)
}

toy_kit::ios_shell!(Wave);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("BEFLIX", "Ken Knowlton, Bell Labs, New Jersey, 1963", "Pictures as grids of cells, written by a program and filmed off a microfilm recorder.").at(-74.40, 40.68)
            .see("Watch his film at the Computer History Museum", "https://www.youtube.com/watch?v=-aUvXn1okbM"),
        Exhibit::sound("MUSIC IV", "Max Mathews and Joan Miller, Bell Labs, New Jersey, 1963", "Instruments built in a program from unit generators. An IBM 7094 computed the sound.").at(-74.40, 40.68)
            .see("Read about it at Wikipedia", "https://en.wikipedia.org/wiki/MUSIC-N"),
        Exhibit::real("Mexican waves", "I. Farkas, D. Helbing and T. Vicsek, 2002", "A crowd behaves like an excitable medium. A few dozen standing at once can start a wave.").at(19.06, 47.47)
            .see("Read the study", "https://arxiv.org/abs/cond-mat/0210073"),
        Exhibit::place("Estadio Azteca, or any full stadium", "A big match, in a lull in play", "Any full crowd can make one. Find a few dozen to stand with you at once.")
            .see("Club América, who play here", "https://www.clubamerica.com.mx/"),
    ]
}
