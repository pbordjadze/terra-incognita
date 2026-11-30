//! The room's pass (`sky.wgsl`): the sky, the ground and the cloud deck, every pixel, over the stars.

use crate::camera::{self, Camera};
use crate::data::Data;
use crate::glow::{self, Glow};
use toy_kit::field::half;
use toy_kit::gpu::textures::Texture;
use toy_kit::Gpu;

/// What the pass is told each frame besides the camera (`sky.wgsl`'s `U`).
pub struct SkyParams {
    pub time: f32,
    pub ppp: f32,
    pub lst_rad: f32,
    pub adapt: f32,
    pub snow: f32,
    pub cloud: f32,
    pub white: f32,
    pub drift: [f32; 2],
    pub breathe: f32,
    pub dark_rule: bool,
}

pub struct SkyPass {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    grid: wgpu::Texture,
    halves: Vec<u16>,
    /// land.png's and sky.png's frames (`U.c`, `U.d` less the time-free parts)
    land: [f32; 5],
    milky: [f32; 3],
    lat_rad: f32,
    _textures: [Texture; 2],
    _skyline: wgpu::Texture,
}

fn sampler(gpu: &Gpu, mode: wgpu::AddressMode) -> wgpu::Sampler {
    gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("skyglow-sky"),
        address_mode_u: mode,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

/// A filterable texture of half floats, four to a texel, written from the CPU.
fn half_texture(gpu: &Gpu, label: &str, width: u32, height: u32) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// The skyline's altitude (degrees) in each column of land.png, read back from its cover (the build tool
/// softens the skyline over a texel: cover = (top - alt) / texel + 0.5), so the pass can draw it sharp at any
/// size instead of in the texture's steps.
pub fn horizon(data: &Data) -> Vec<f32> {
    let (w, h) = (data.land.width as usize, data.land.height as usize);
    let v = &data.view;
    let texel = (v.alt_top - v.alt_bottom) / h as f32;
    (0..w)
        .map(|c| {
            let a = |r: usize| data.land.data[(r * w + c) * 4 + 3] as f32 / 255.0;
            match (0..h).find(|&r| a(r) > 0.0) {
                Some(r) => v.alt_top - (r as f32 + 0.5) * texel + (a(r) - 0.5) * texel,
                None => v.alt_bottom,
            }
        })
        .collect()
}

fn skyline(gpu: &Gpu, data: &Data) -> (wgpu::Texture, wgpu::TextureView) {
    let line = horizon(data);
    let t = half_texture(gpu, "skyglow-skyline", line.len() as u32, 1);
    let halves: Vec<u16> = line.iter().flat_map(|&a| [half(a), 0, 0, 0]).collect();
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &t,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytemuck::cast_slice(&halves),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(line.len() as u32 * 8),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: line.len() as u32,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    let view = t.create_view(&Default::default());
    (t, view)
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    entry(
        binding,
        wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
    )
}

/// The pass's bindings: the uniform, the Milky Way, the land, the glow grid, two samplers, the skyline.
fn layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("skyglow-sky"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                tex_entry(1),
                tex_entry(2),
                tex_entry(3),
                entry(
                    4,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
                entry(
                    5,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
                tex_entry(6),
            ],
        })
}

impl SkyPass {
    pub fn new(gpu: &Gpu, data: &Data) -> SkyPass {
        let src = format!(
            "{}\n{}\n{}",
            camera::WGSL,
            crate::optics::WGSL,
            include_str!("sky.wgsl")
        );
        let shader = gpu.shader("skyglow-sky", &src);
        let milky = Texture::from_pixels(gpu, "skyglow-milky-way", &data.milky_way, false);
        let land = Texture::flat(gpu, "skyglow-land", &data.land);
        let grid = half_texture(gpu, "skyglow-glow", glow::GW as u32, glow::GH as u32);
        let (horizon, horizon_view) = skyline(gpu, data);
        let grid_view = grid.create_view(&Default::default());
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("skyglow-sky"),
            size: 32 * 4,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = layout(gpu);
        let wrap_s = sampler(gpu, wgpu::AddressMode::Repeat);
        let clamp_s = sampler(gpu, wgpu::AddressMode::ClampToEdge);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skyglow-sky"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&milky.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&land.view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&grid_view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&wrap_s),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&clamp_s),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(&horizon_view),
                },
            ],
        });
        let over = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        };
        let pipeline = gpu.fullscreen_pipeline("skyglow-sky", &shader, &[&bgl], Some(over));
        let v = &data.view;
        SkyPass {
            pipeline,
            bind,
            uniform,
            grid,
            halves: Vec::with_capacity(glow::GW * glow::GH * 4),
            land: [v.az0, v.az_half, v.alt_top, v.alt_bottom, v.max_km],
            milky: [data.sky.log_lo, data.sky.log_hi, data.sky.dec_min],
            lat_rad: (data.sky.lat as f32).to_radians(),
            _textures: [milky, land],
            _skyline: horizon,
        }
    }

    /// Sends the glow grid (cd/m², a thousand times over, as half floats).
    pub fn upload(&mut self, gpu: &Gpu, g: &Glow) {
        self.halves.clear();
        for c in &g.cells {
            for v in c {
                self.halves.push(half((v * 1000.0).clamp(0.0, 60000.0)));
            }
        }
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.grid,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&self.halves),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(glow::GW as u32 * 8),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: glow::GW as u32,
                height: glow::GH as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    pub fn render(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        cam: &Camera,
        glow_az0: f32,
        p: &SkyParams,
    ) {
        let c = cam.uniform();
        let l = self.land;
        let m = self.milky;
        let data: [f32; 32] = [
            c[0],
            c[1],
            c[2],
            c[3],
            c[4],
            c[5],
            c[6],
            c[7],
            p.time,
            p.ppp,
            p.lst_rad,
            self.lat_rad,
            p.adapt,
            p.snow,
            p.cloud,
            p.white,
            l[0],
            l[1],
            l[2],
            l[3],
            l[4],
            m[0],
            m[1],
            m[2],
            glow_az0,
            glow::AZ_SPAN,
            glow::ALT_LO,
            glow::ALT_HI,
            p.drift[0],
            p.drift[1],
            p.breathe,
            if p.dark_rule { 1.0 } else { 0.0 },
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("skyglow-sky"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
