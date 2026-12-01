//! The image generator's two halves on the GPU: the frame drawn into a period raster (`gardner.wgsl`),
//! then shown on the glass a raster pixel to a block of screen pixels, unsmoothed (`blit.wgsl`). On the
//! CPU, as the patent's object processors did, each ellipsoid's image is bounded, the ellipsoids ranked
//! nearest first and each subframe given the list of those that fall on it.

use crate::cloud::Shape;
use toy_kit::Gpu;

/// The most ellipsoids a frame holds (the shader's uniform array), and the raster's shorter side.
pub const MAX_ELLS: usize = 192;
pub const RASTER: u32 = 480;
const TILE: u32 = 32;
const MAX_TILES: usize = 4096;
const MAX_ITEMS: usize = 32768;
/// The shader looks at no more than this many ellipsoids a subframe.
const PER_TILE: u32 = 96;

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Ell {
    c: [f32; 4],
    m: [[f32; 4]; 3],
    tex: [f32; 4],
    col: [f32; 4],
    thr: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct Frame {
    right: [f32; 4],
    up: [f32; 4],
    fwd: [f32; 4],
    cam: [f32; 4],
    screen: [f32; 4],
    sun: [f32; 4],
    ground: [f32; 4],
    tiles: [f32; 4],
}

/// The camera: where (render frame, m), its axes, and the tangents of its half angles.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub pos: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub fwd: [f64; 3],
    pub tan: [f64; 2],
}

/// What the frame's light and ground are: toward the sun, the ground under the camera, the time.
pub struct Light {
    pub sun: [f32; 3],
    pub ground: [f64; 2],
    pub time: f64,
    /// How deep the eye is in cloud (0 clear .. 1 whiteout).
    pub fog: f32,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub struct Scene {
    draw: wgpu::RenderPipeline,
    blit: wgpu::RenderPipeline,
    frame: wgpu::Buffer,
    ells: wgpu::Buffer,
    heads: wgpu::Buffer,
    items: wgpu::Buffer,
    draw_bind: wgpu::BindGroup,
    blit_layout: wgpu::BindGroupLayout,
    blit_bind: wgpu::BindGroup,
    raster: wgpu::TextureView,
    size: [u32; 2],
    tiles: [u32; 2],
    // the frame's lists, kept between frames
    order: Vec<(f64, usize, [f64; 4])>,
    gpu_ells: Vec<Ell>,
    counts: Vec<u32>,
    head: Vec<[u32; 2]>,
    list: Vec<u32>,
    covers: Vec<[u32; 4]>,
}

/// The raster for a screen of `w` by `h` pixels: `RASTER` across the shorter side.
pub fn raster_size(w: u32, h: u32) -> [u32; 2] {
    let (w, h) = (w.max(1) as f64, h.max(1) as f64);
    let s = RASTER as f64 / w.min(h);
    [
        ((w * s).round() as u32).clamp(16, 1400),
        ((h * s).round() as u32).clamp(16, 1400),
    ]
}

fn storage(gpu: &Gpu, label: &str, bytes: u64) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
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

fn storage_ty() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Storage { read_only: true },
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn raster_view(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("rollcloud raster"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn blit_bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("rollcloud blit"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(view),
        }],
    })
}

impl Scene {
    pub fn new(gpu: &Gpu, width: u32, height: u32) -> Scene {
        let frame = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("rollcloud frame"),
            size: std::mem::size_of::<Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ells = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("rollcloud ellipsoids"),
            size: (std::mem::size_of::<Ell>() * MAX_ELLS) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let heads = storage(gpu, "rollcloud subframes", (MAX_TILES * 8) as u64);
        let items = storage(gpu, "rollcloud lists", (MAX_ITEMS * 4) as u64);
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("rollcloud draw"),
                entries: &[
                    entry(0, uniform_ty()),
                    entry(1, uniform_ty()),
                    entry(2, storage_ty()),
                    entry(3, storage_ty()),
                ],
            });
        let draw_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rollcloud draw"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: frame.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: ells.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: heads.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: items.as_entire_binding(),
                },
            ],
        });
        let shader = gpu.shader("rollcloud gardner", include_str!("gardner.wgsl"));
        let draw = gpu.fullscreen_pipeline("rollcloud gardner", &shader, &[&layout], None);
        let blit_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("rollcloud blit"),
                entries: &[entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                )],
            });
        let bshader = gpu.shader("rollcloud blit", include_str!("blit.wgsl"));
        let blit = gpu.fullscreen_pipeline("rollcloud blit", &bshader, &[&blit_layout], None);
        let size = raster_size(width, height);
        let raster = raster_view(gpu, size);
        let blit_bind = blit_bind(gpu, &blit_layout, &raster);
        Scene {
            draw,
            blit,
            frame,
            ells,
            heads,
            items,
            draw_bind,
            blit_layout,
            blit_bind,
            raster,
            size,
            tiles: [size[0].div_ceil(TILE), size[1].div_ceil(TILE)],
            order: Vec::with_capacity(512),
            gpu_ells: Vec::with_capacity(MAX_ELLS),
            counts: Vec::with_capacity(MAX_TILES),
            head: Vec::with_capacity(MAX_TILES),
            list: Vec::with_capacity(MAX_ITEMS),
            covers: Vec::with_capacity(MAX_ELLS),
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        let size = raster_size(width, height);
        if size == self.size {
            return;
        }
        self.size = size;
        self.tiles = [size[0].div_ceil(TILE), size[1].div_ceil(TILE)];
        self.raster = raster_view(gpu, size);
        self.blit_bind = blit_bind(gpu, &self.blit_layout, &self.raster);
    }

    /// The raster's size (pixels).
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// Where an ellipsoid's image falls (subframes: x0, y0, x1, y1, inclusive), or None if off the raster.
    fn cover(&self, cs: [f64; 4], cam: &Camera) -> Option<[u32; 4]> {
        let [x, y, z, r] = cs;
        let (nx, ny) = (self.tiles[0] - 1, self.tiles[1] - 1);
        if z + r < 0.5 {
            return None;
        }
        if z - r < 1.0 {
            return Some([0, 0, nx, ny]);
        }
        let lo = |a: f64| if a < 0.0 { a / (z - r) } else { a / (z + r) };
        let hi = |a: f64| if a > 0.0 { a / (z - r) } else { a / (z + r) };
        let x0 = lo(x - r) / cam.tan[0];
        let x1 = hi(x + r) / cam.tan[0];
        let y0 = lo(y - r) / cam.tan[1];
        let y1 = hi(y + r) / cam.tan[1];
        if x1 < -1.0 || x0 > 1.0 || y1 < -1.0 || y0 > 1.0 {
            return None;
        }
        let (w, h, t) = (self.size[0] as f64, self.size[1] as f64, TILE as f64);
        let tx = |n: f64, m: u32| (((n + 1.0) * 0.5 * w / t).floor().max(0.0) as u32).min(m);
        let ty = |n: f64, m: u32| (((1.0 - n) * 0.5 * h / t).floor().max(0.0) as u32).min(m);
        Some([tx(x0, nx), ty(y1, ny), tx(x1, nx), ty(y0, ny)])
    }

    /// Ranks the shapes nearest first, keeps those in view (at most `MAX_ELLS`), and gives each
    /// subframe its list.
    pub fn prepare(&mut self, gpu: &Gpu, shapes: &[Shape], cam: &Camera, light: &Light) {
        self.order.clear();
        for (i, s) in shapes.iter().enumerate() {
            let d = [
                s.c[0] - cam.pos[0],
                s.c[1] - cam.pos[1],
                s.c[2] - cam.pos[2],
            ];
            let r = s.r.iter().fold(0.0f32, |a, &b| a.max(b)) as f64;
            let cs = [dot(d, cam.right), dot(d, cam.up), dot(d, cam.fwd), r];
            if !cs.iter().all(|v| v.is_finite()) || cs[2] + r < 0.5 {
                continue;
            }
            self.order.push((dot(d, d).sqrt() - r * 0.3, i, cs));
        }
        self.order.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.gpu_ells.clear();
        self.covers.clear();
        let order = std::mem::take(&mut self.order);
        for &(_, i, cs) in &order {
            if self.gpu_ells.len() >= MAX_ELLS {
                break;
            }
            let Some(cover) = self.cover(cs, cam) else {
                continue;
            };
            self.gpu_ells.push(ell(&shapes[i], cam));
            self.covers.push(cover);
        }
        self.order = order;
        self.bin();
        let f = frame(self, cam, light);
        gpu.queue
            .write_buffer(&self.frame, 0, bytemuck::bytes_of(&f));
        if !self.gpu_ells.is_empty() {
            gpu.queue
                .write_buffer(&self.ells, 0, bytemuck::cast_slice(&self.gpu_ells));
        }
        gpu.queue
            .write_buffer(&self.heads, 0, bytemuck::cast_slice(&self.head));
        if !self.list.is_empty() {
            gpu.queue
                .write_buffer(&self.items, 0, bytemuck::cast_slice(&self.list));
        }
    }

    /// Each subframe's list of ellipsoids, nearest first (a count, then the lists end to end).
    fn bin(&mut self) {
        let n = (self.tiles[0] * self.tiles[1]) as usize;
        let n = n.min(MAX_TILES);
        self.counts.clear();
        self.counts.resize(n, 0);
        for c in &self.covers {
            for ty in c[1]..=c[3] {
                for tx in c[0]..=c[2] {
                    let k = (ty * self.tiles[0] + tx) as usize;
                    if k < n {
                        self.counts[k] = (self.counts[k] + 1).min(PER_TILE);
                    }
                }
            }
        }
        self.head.clear();
        let mut start = 0u32;
        for &c in &self.counts {
            let c = c.min((MAX_ITEMS as u32).saturating_sub(start));
            self.head.push([start, 0]);
            start += c;
        }
        self.list.clear();
        self.list.resize(start as usize, 0);
        for (i, c) in self.covers.iter().enumerate() {
            for ty in c[1]..=c[3] {
                for tx in c[0]..=c[2] {
                    let k = (ty * self.tiles[0] + tx) as usize;
                    if k >= n {
                        continue;
                    }
                    let h = &mut self.head[k];
                    let room = self.counts[k].min((MAX_ITEMS as u32).saturating_sub(h[0]));
                    if h[1] < room {
                        self.list[(h[0] + h[1]) as usize] = i as u32;
                        h[1] += 1;
                    }
                }
            }
        }
        if self.head.is_empty() {
            self.head.push([0, 0]);
        }
        if self.list.is_empty() {
            self.list.push(0);
        }
    }

    /// Draws the frame into the raster, then the raster onto `target`.
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for (view, pipe, bind) in [
            (&self.raster, &self.draw, &self.draw_bind),
            (target, &self.blit, &self.blit_bind),
        ] {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rollcloud"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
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
            rp.set_pipeline(pipe);
            rp.set_bind_group(0, bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// A shape as the shader takes it: its middle from the camera, the map into its unit sphere, its
/// roll's axis (from the camera) and turn.
fn ell(s: &Shape, cam: &Camera) -> Ell {
    let c = [
        (s.c[0] - cam.pos[0]) as f32,
        (s.c[1] - cam.pos[1]) as f32,
        (s.c[2] - cam.pos[2]) as f32,
    ];
    let mut m = [[0.0f32; 4]; 3];
    for (row, (axis, r)) in m.iter_mut().zip(s.axes.iter().zip(s.r.iter())) {
        let k = 1.0 / r.max(1e-3);
        *row = [axis[0] * k, axis[1] * k, axis[2] * k, 0.0];
    }
    Ell {
        c: [c[0], c[1], c[2], s.kind],
        m,
        tex: [
            (s.spin[0] - cam.pos[0]) as f32,
            (s.spin[1] - cam.pos[2]) as f32,
            s.spin[2] as f32,
            0.0,
        ],
        col: s.col,
        thr: s.thr,
    }
}

fn frame(s: &Scene, cam: &Camera, light: &Light) -> Frame {
    let v4 = |a: [f64; 3]| [a[0] as f32, a[1] as f32, a[2] as f32, 0.0];
    let pixel = 2.0 * cam.tan[1] / s.size[1] as f64;
    Frame {
        right: v4(cam.right),
        up: v4(cam.up),
        fwd: v4(cam.fwd),
        cam: [
            cam.pos[0] as f32,
            cam.pos[1] as f32,
            cam.pos[2] as f32,
            (light.time % 3600.0) as f32,
        ],
        screen: [
            s.size[0] as f32,
            s.size[1] as f32,
            cam.tan[0] as f32,
            cam.tan[1] as f32,
        ],
        sun: [light.sun[0], light.sun[1], light.sun[2], 0.0],
        ground: [
            light.ground[0] as f32,
            light.ground[1] as f32,
            pixel as f32,
            s.gpu_ells.len() as f32,
        ],
        tiles: [s.tiles[0] as f32, s.tiles[1] as f32, TILE as f32, light.fog],
    }
}
