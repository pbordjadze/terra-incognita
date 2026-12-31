//! What the GPU holds: the page's ink and the card's (two channels a pixel: how dense, how browned), the
//! carved blocks side by side in one atlas (a texel's height, ink and grain), and one uniform of where
//! everything lies. `page.wgsl` draws the paper, the ink on it, the card, the box and the blocks.

use crate::carve::Block;
use crate::press::Sheet;
use toy_kit::Gpu;

const WGSL: &str = include_str!("page.wgsl");
/// Blocks drawn at once: the box's seven, the one in the hand and the keeper's.
pub const BLOCKS: usize = 10;
/// Fresh impressions whose ink still shines.
pub const WET: usize = 8;
/// Cards shown waiting in the barrel.
pub const MINIS: usize = 6;

/// One block drawn: where (points), its texels in the atlas, its turn, how high it is lifted, face up or
/// its back, how shown.
#[derive(Clone, Copy, Default)]
pub struct BlockDraw {
    pub center: [f32; 2],
    pub half: [f32; 2],
    pub uv: [f32; 4],
    pub turn: f32,
    pub lift: f32,
    pub face: bool,
    pub alpha: f32,
    pub stuff: f32,
}

/// The uniform, as `page.wgsl`'s `U`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniform {
    pub screen: [f32; 4],
    pub card: [f32; 4],
    pub card2: [f32; 4],
    pub log: [f32; 4],
    pub log2: [f32; 4],
    pub tray: [f32; 4],
    pub pad: [f32; 4],
    pub misc: [f32; 4],
    pub blocks: [[f32; 16]; BLOCKS],
    pub wet: [[f32; 4]; WET],
    pub wet_age: [[f32; 4]; 2],
    pub minis: [[f32; 4]; MINIS],
}

impl Default for Uniform {
    fn default() -> Self {
        bytemuck::Zeroable::zeroed()
    }
}

impl BlockDraw {
    pub fn pack(&self) -> [f32; 16] {
        [
            self.center[0],
            self.center[1],
            self.half[0],
            self.half[1],
            self.uv[0],
            self.uv[1],
            self.uv[2],
            self.uv[3],
            self.turn,
            self.lift,
            if self.face { 1.0 } else { 0.0 },
            self.alpha,
            self.stuff,
            0.0,
            0.0,
            0.0,
        ]
    }
}

/// The blocks' places in the atlas (texels: x, y, w, h), packed in shelves.
pub fn pack_atlas(sizes: &[(usize, usize)]) -> ([u32; 2], Vec<[usize; 4]>) {
    const W: usize = 1024;
    let (mut x, mut y, mut shelf) = (0usize, 0usize, 0usize);
    let mut out = Vec::with_capacity(sizes.len());
    for &(w, h) in sizes {
        if x + w > W {
            x = 0;
            y += shelf + 1;
            shelf = 0;
        }
        out.push([x, y, w, h]);
        x += w + 1;
        shelf = shelf.max(h);
    }
    ([W as u32, (y + shelf + 1) as u32], out)
}

pub struct Gpu2 {
    pipeline: toy_kit::later::Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    bind: Option<wgpu::BindGroup>,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    pub page: wgpu::Texture,
    pub card: wgpu::Texture,
    pub atlas: wgpu::Texture,
    pub atlas_size: [u32; 2],
    /// a scratch row buffer for uploads, kept
    staging: Vec<u8>,
}

fn tex(gpu: &Gpu, label: &str, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl Gpu2 {
    pub fn new(gpu: &Gpu, page: [u32; 2], card: [u32; 2], atlas: [u32; 2]) -> Gpu2 {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("barrel uniform"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding: u32, ty: wgpu::BindingType| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let t = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("barrel"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                    entry(1, t),
                    entry(2, t),
                    entry(3, t),
                    entry(
                        4,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    ),
                ],
            });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            toy_kit::later::Later::new(move || {
                let shader = gpu.shader("barrel page", WGSL);
                gpu.fullscreen_pipeline("barrel page", &shader, &[&bgl], None)
            })
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("barrel"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut g = Gpu2 {
            pipeline,
            bgl,
            bind: None,
            uniform,
            sampler,
            page: tex(gpu, "barrel page ink", page, wgpu::TextureFormat::Rg8Unorm),
            card: tex(gpu, "barrel card ink", card, wgpu::TextureFormat::Rg8Unorm),
            atlas: tex(gpu, "barrel blocks", atlas, wgpu::TextureFormat::Rgba8Unorm),
            atlas_size: atlas,
            staging: Vec::new(),
        };
        g.rebind(gpu);
        g
    }

    /// New ink textures for a new screen.
    pub fn resize(&mut self, gpu: &Gpu, page: [u32; 2], card: [u32; 2]) {
        self.page = tex(gpu, "barrel page ink", page, wgpu::TextureFormat::Rg8Unorm);
        self.card = tex(gpu, "barrel card ink", card, wgpu::TextureFormat::Rg8Unorm);
        self.rebind(gpu);
    }

    fn rebind(&mut self, gpu: &Gpu) {
        let views =
            [&self.page, &self.card, &self.atlas].map(|t| t.create_view(&Default::default()));
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("barrel"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&views[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Sends a sheet's changed pixels to its texture.
    pub fn upload_sheet(&mut self, gpu: &Gpu, sheet: &mut Sheet, card: bool) {
        let Some([x0, y0, x1, y1]) = sheet.dirty.take() else {
            return;
        };
        let (x1, y1) = (x1.min(sheet.w), y1.min(sheet.h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let w = x1 - x0;
        // rows padded to 256 bytes, as a copy wants (write_texture doesn't, but keeps it plain)
        let row = w * 2;
        self.staging.clear();
        self.staging.reserve(row * (y1 - y0));
        for y in y0..y1 {
            for x in x0..x1 {
                let i = y * sheet.w + x;
                self.staging.push(sheet.dens[i]);
                self.staging.push(sheet.age[i]);
            }
        }
        let target = if card { &self.card } else { &self.page };
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: target,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: x0 as u32,
                    y: y0 as u32,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &self.staging,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row as u32),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: w as u32,
                height: (y1 - y0) as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Sends a block's texels to its place in the atlas.
    pub fn upload_block(&mut self, gpu: &Gpu, b: &Block, at: [usize; 4]) {
        self.staging.clear();
        self.staging.reserve(b.w * b.h * 4);
        for i in 0..b.w * b.h {
            let h = b.height[i];
            self.staging.push((h.clamp(0.0, 1.06) / 1.06 * 255.0) as u8);
            self.staging.push((b.ink[i].clamp(0.0, 1.0) * 255.0) as u8);
            self.staging
                .push(((b.grain[i] * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8);
            self.staging.push(if h > 0.0 { 255 } else { 0 });
        }
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.atlas,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: at[0] as u32,
                    y: at[1] as u32,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &self.staging,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some((b.w * 4) as u32),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: b.w as u32,
                height: b.h as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, u: &Uniform) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("barrel page"),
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
            pass.set_pipeline(self.pipeline.wait());
            if let Some(b) = &self.bind {
                pass.set_bind_group(0, b, &[]);
            }
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
