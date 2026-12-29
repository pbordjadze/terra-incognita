//! The lamp and the camera, on the GPU. The tank's water goes up as a small texture (its height, its
//! shells, its depth: `lamp.wgsl` reads it); a mesh of rays, two each way through each cell, throws the lamp's light
//! through it onto a paper the size of the screen (adding where the rays cross); and the camera
//! (`screen.wgsl`) photographs that paper with the shells on it onto 16 mm.
//!
//! Both pipelines are made on a thread of their own from `new` (`Later`), as the kit's field's is.

use crate::tank::{Tank, MARGIN};
use toy_kit::later::Later;
use toy_kit::Gpu;

const LAMP: &str = include_str!("lamp.wgsl");
const SCREEN: &str = include_str!("screen.wgsl");
/// How far the glass domes under the shoals bend a ray (cells).
const GLASS: f32 = 0.5;
/// The paper's format: light that adds without clipping. One channel, at the screen's own pixels: a fold
/// of light is a sliver of triangles thinner than a pixel, which a coarser paper caught as beads.
const PAPER: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
/// How far a fold's light is held from going to a point (its square, against the Jacobian's): at most
/// some four and a half times the even light, so its edge is a line, not a string of beads.
const HELD: f32 = 0.05;
/// The lamp's size: how soft each edge of light is on the paper (px).
const SOFT: f32 = 1.2;

/// What the camera is told each frame.
#[derive(Clone, Copy, Default)]
pub struct Shot {
    pub frame: f32,
    pub weave: [f32; 2],
    pub flicker: f32,
    pub still: bool,
    pub t: f32,
    /// each shell's middle (px), turn, half length (px), and seconds since it was set down
    pub shells: [([f32; 4], f32); 6],
    pub count: usize,
}

pub struct Lamp {
    /// the water's grid and the paper's size (px), and pixels a cell on the paper and on the screen
    grid: [u32; 2],
    paper_size: [u32; 2],
    water: wgpu::Texture,
    paper: wgpu::TextureView,
    rays: Later<wgpu::RenderPipeline>,
    camera: Later<wgpu::RenderPipeline>,
    ray_bind: wgpu::BindGroup,
    cam_bind: wgpu::BindGroup,
    ray_u: wgpu::Buffer,
    cam_u: wgpu::Buffer,
    rays_n: u32,
    /// each cell's bend of a ray and its shell, as sent up
    bends: Vec<[f32; 2]>,
    /// the water smoothed over its neighbours (and the pass across, on the way)
    soft: Vec<f32>,
    across: Vec<f32>,
    /// the water with a shell's cells holding the water round them, and which cells are water
    held: Vec<f32>,
    known: Vec<bool>,
    /// the water's mean square over about a wavelength round each cell
    env: Vec<f32>,
    /// cells a screen pixel (for the camera's shells)
    pub cell_px: f32,
}

fn entry(
    binding: u32,
    ty: wgpu::BindingType,
    vis: wgpu::ShaderStages,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty,
        count: None,
    }
}

fn uniform_ty() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn texture_ty(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

/// The camera's sampler of the paper: linear.
fn paper_sampler(gpu: &Gpu) -> wgpu::Sampler {
    gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("stickchart paper"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    })
}

/// Rays a cell each way: the surface between the cells is a smooth spline, so the light's folds run
/// in smooth curves, not the sawtooth of a ray a cell.
const SUB: u32 = 2;

/// The rays' strips: two rows of rays a strip, its ends doubled to join the next.
fn rays_for(grid: [u32; 2]) -> u32 {
    let w = (grid[0] - 1) * SUB + 1;
    let h = (grid[1] - 1) * SUB + 1;
    (h - 1) * (2 * w + 2)
}

/// A plain 2D texture the shaders read, `usage` beside that.
fn texture(
    gpu: &Gpu,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | usage,
        view_formats: &[],
    })
}

/// The rays' bindings (their numbers, the water) and the camera's (its numbers, the paper, a sampler).
fn layouts(gpu: &Gpu) -> (wgpu::BindGroupLayout, wgpu::BindGroupLayout) {
    let both = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
    let frag = wgpu::ShaderStages::FRAGMENT;
    let rays = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stickchart rays"),
            entries: &[
                entry(0, uniform_ty(), both),
                entry(1, texture_ty(false), wgpu::ShaderStages::VERTEX),
            ],
        });
    let sampler = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
    let camera = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stickchart camera"),
            entries: &[
                entry(0, uniform_ty(), frag),
                entry(1, texture_ty(true), frag),
                entry(2, sampler, frag),
            ],
        });
    (rays, camera)
}

impl Lamp {
    /// For a tank of `grid` cells laid over a screen of `size` px.
    pub fn new(gpu: &Gpu, grid: [u32; 2], size: [u32; 2]) -> Lamp {
        let size = [size[0].max(1), size[1].max(1)];
        let paper_size = size;
        let water = texture(
            gpu,
            "stickchart water",
            grid,
            wgpu::TextureFormat::Rg32Float,
            wgpu::TextureUsages::COPY_DST,
        );
        let paper_tex = texture(
            gpu,
            "stickchart paper",
            paper_size,
            PAPER,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        );
        let paper = paper_tex.create_view(&Default::default());
        let water_view = water.create_view(&Default::default());
        let ray_u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stickchart rays"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let cam_u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stickchart camera"),
            size: 48 + 6 * 16 * 2,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (ray_layout, cam_layout) = layouts(gpu);
        let sampler = paper_sampler(gpu);
        let ray_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stickchart rays"),
            layout: &ray_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ray_u.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&water_view),
                },
            ],
        });
        let cam_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stickchart camera"),
            layout: &cam_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: cam_u.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&paper),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let rays = {
            let (gpu, layout) = (gpu.clone(), ray_layout.clone());
            Later::new(move || ray_pipeline(&gpu, &layout))
        };
        let camera = {
            let (gpu, layout) = (gpu.clone(), cam_layout.clone());
            Later::new(move || {
                let shader = gpu.shader("stickchart camera", SCREEN);
                gpu.fullscreen_pipeline("stickchart camera", &shader, &[&layout], None)
            })
        };
        let visible = grid[0] as f32 - 2.0 * MARGIN as f32;
        Lamp {
            grid,
            paper_size,
            water,
            paper,
            rays,
            camera,
            ray_bind,
            cam_bind,
            ray_u,
            cam_u,
            rays_n: rays_for(grid),
            bends: Vec::new(),
            soft: Vec::new(),
            across: Vec::new(),
            held: Vec::new(),
            known: Vec::new(),
            env: Vec::new(),
            cell_px: size[0] as f32 / visible,
        }
    }

    pub fn ready(&mut self) -> bool {
        // both, not just the first that is done
        let a = self.rays.ready();
        let b = self.camera.ready();
        a && b
    }

    /// Sends the water up (`water`, the heights to show; the shells and depth from `tank`) and throws the lamp's light through it onto the paper.
    pub fn expose(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        tank: &Tank,
        water: &[f32],
        fall: f32,
    ) {
        let n = (self.grid[0] * self.grid[1]) as usize;
        if tank.h.len() != n || water.len() != n {
            return;
        }
        self.held.clear();
        self.held.extend_from_slice(water);
        hold_into_shells(
            &mut self.held,
            &tank.wall,
            self.grid[0] as usize,
            &mut self.known,
        );
        smooth(
            &self.held,
            self.grid[0] as usize,
            &mut self.soft,
            &mut self.across,
        );
        envelope(
            &self.soft,
            self.grid[0] as usize,
            &mut self.env,
            &mut self.across,
        );
        self.bends.clear();
        self.bends.extend((0..n).map(|i| {
            let h = self.soft[i];
            let h = if h.is_finite() {
                h.clamp(-8.0, 8.0)
            } else {
                0.0
            };
            [bend(h, self.env[i], tank.depth[i], fall), tank.wall[i]]
        }));
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.water,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&self.bends),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.grid[0] * 8),
                rows_per_image: Some(self.grid[1]),
            },
            wgpu::Extent3d {
                width: self.grid[0],
                height: self.grid[1],
                depth_or_array_layers: 1,
            },
        );
        let p = self.paper_size;
        let cell = p[0] as f32 / (self.grid[0] as f32 - 2.0 * MARGIN as f32);
        let u: [f32; 12] = [
            self.grid[0] as f32,
            self.grid[1] as f32,
            MARGIN as f32,
            cell,
            p[0] as f32,
            p[1] as f32,
            HELD,
            SUB as f32,
            (p[0] as f32).hypot(p[1] as f32) * 0.85,
            0.0,
            0.0,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.ray_u, 0, bytemuck::cast_slice(&u));
        let pipe = self.rays.wait();
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stickchart rays"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.paper,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &self.ray_bind, &[]);
        pass.draw(0..self.rays_n, 0..1);
    }

    /// Photographs the paper and the shells into `target` of `size` px.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f32,
        shot: &Shot,
    ) {
        let mut u = vec![
            size[0] as f32,
            size[1] as f32,
            ppp,
            shot.frame,
            shot.weave[0],
            shot.weave[1],
            shot.flicker,
            if shot.still { 1.0 } else { 0.0 },
            shot.count as f32,
            shot.t,
            SOFT,
            0.0,
        ];
        for (s, _) in &shot.shells {
            u.extend_from_slice(s);
        }
        for (_, age) in &shot.shells {
            u.extend_from_slice(&[*age, 0.0, 0.0, 0.0]);
        }
        gpu.queue
            .write_buffer(&self.cam_u, 0, bytemuck::cast_slice(&u));
        let pipe = self.camera.wait();
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stickchart camera"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipe);
        pass.set_bind_group(0, &self.cam_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// The rays' pipeline: the mesh's vertices from their index alone, their light added on the paper.
fn ray_pipeline(gpu: &Gpu, layout: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let shader = gpu.shader("stickchart rays", LAMP);
    let pl = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stickchart rays"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("stickchart rays"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: PAPER,
                    blend: Some(wgpu::BlendState {
                        color: add,
                        alpha: add,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

/// The water as the lamp sees it: each cell with its neighbours by 1-2-1 each way. A surface's wrinkles
/// a cell wide (the grid's own, which the wave equation leaves when a shell is lifted) would otherwise
/// throw the lamp's light into glitter; a real meniscus and the paper's distance blur them so.
fn smooth(h: &[f32], nx: usize, out: &mut Vec<f32>, across: &mut Vec<f32>) {
    let n = h.len();
    across.clear();
    across.resize(n, 0.0);
    out.clear();
    out.resize(n, 0.0);
    if nx < 3 || n < 3 * nx {
        out.copy_from_slice(h);
        return;
    }
    for (row, a) in h.chunks_exact(nx).zip(across.chunks_exact_mut(nx)) {
        a[0] = row[0];
        a[nx - 1] = row[nx - 1];
        for x in 1..nx - 1 {
            a[x] = 0.25 * (row[x - 1] + row[x + 1]) + 0.5 * row[x];
        }
    }
    out[..nx].copy_from_slice(&across[..nx]);
    out[n - nx..].copy_from_slice(&across[n - nx..]);
    for i in nx..n - nx {
        out[i] = 0.25 * (across[i - nx] + across[i + nx]) + 0.5 * across[i];
    }
}

/// A shell's cells, which hold no water, given the water round them (the mean of their neighbours that
/// are water, a few cells in): the lamp's smooth surface then runs on under the shell, and its bend never
/// drops off a cliff at the shell's edge (which threw a bright tuft against it).
fn hold_into_shells(h: &mut [f32], wall: &[f32], nx: usize, known: &mut Vec<bool>) {
    let n = h.len();
    known.clear();
    known.extend(wall.iter().map(|&w| w < 0.99));
    if nx < 3 || wall.len() != n || known.iter().all(|&k| k) {
        return;
    }
    for _ in 0..3 {
        for i in nx..n - nx {
            if known[i] {
                continue;
            }
            let mut sum = 0.0;
            let mut count = 0.0;
            for j in [i - 1, i + 1, i - nx, i + nx] {
                if known[j] {
                    sum += h[j];
                    count += 1.0;
                }
            }
            if count > 0.0 {
                h[i] = sum / count;
                known[i] = true;
            }
        }
    }
}

/// The bend a cell gives a ray (cells aside, on the paper): the water's height, and the domes of glass
/// (1 - depth) more weakly. Where the sea round it runs higher than the bare swell (`mean_sq`, heaped
/// against a shell or crossed in its lee) it bends much as the bare swell does: a lens that
/// focused twice as hard there folded the light into flat slabs and streaks. (Scaled over a wavelength,
/// not crest by crest, so each crest keeps its own shape; squashing each crest's top had ringed it.)
fn bend(h: f32, mean_sq: f32, depth: f32, fall: f32) -> f32 {
    // (most of the way, not all: the lee's crossing still stands out a little brighter than the open sea)
    // (its 3/8 power, as roots: no power function a cell)
    let q = (2.0 * mean_sq).max(1.0).sqrt().sqrt();
    let swell = q * q.sqrt();
    h / swell * fall + (1.0 - depth) * GLASS
}

/// The swell's strength round each cell: the mean of the water's square over a box some half a wavelength
/// across (each way in turn, by running sums), so the lamp can tell a heaped or crossed sea from the bare
/// swell without seeing each crest.
fn envelope(h: &[f32], nx: usize, out: &mut Vec<f32>, across: &mut Vec<f32>) {
    const R: usize = 5;
    let n = h.len();
    out.clear();
    out.resize(n, 0.0);
    across.clear();
    across.resize(n, 0.0);
    if nx == 0 || !n.is_multiple_of(nx) {
        return;
    }
    let ny = n / nx;
    let w = 1.0 / (2 * R + 1) as f32;
    for y in 0..ny {
        let row = &h[y * nx..(y + 1) * nx];
        let a = &mut across[y * nx..(y + 1) * nx];
        let mut sum = 0.0;
        for x in 0..(R + 1).min(nx) {
            sum += row[x] * row[x];
        }
        for x in 0..nx {
            a[x] = sum * w;
            if x + R + 1 < nx {
                sum += row[x + R + 1] * row[x + R + 1];
            }
            if x >= R {
                sum -= row[x - R] * row[x - R];
            }
        }
    }
    for x in 0..nx {
        let mut sum = 0.0;
        for y in 0..(R + 1).min(ny) {
            sum += across[y * nx + x];
        }
        for y in 0..ny {
            out[y * nx + x] = sum * w;
            if y + R + 1 < ny {
                sum += across[(y + R + 1) * nx + x];
            }
            if y >= R {
                sum -= across[(y - R) * nx + x];
            }
        }
    }
}
