//! The two passes on the GPU: the frame buffer (`frame.wgsl`: 512 lines, one sample a picture element, each
//! a reflection-mapped lookup) and the film recorder (`film.wgsl`: the three separations exposed off the tube
//! onto the phone's screen).

use crate::salt::M;
use crate::sky;
use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// The frame buffer's lines, top to bottom of the screen: Utah's frame buffer was 512 by 512.
pub const LINES: u32 = 512;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Uniform {
    pub cam: [f32; 4],
    pub view: [f32; 4],
    pub fb: [f32; 4],
    pub sun: [f32; 4],
    pub water: [f32; 4],
    pub wind: [f32; 4],
    pub film: [f32; 4],
    pub film2: [f32; 4],
    pub comps: [[f32; 4]; 8],
    pub waves: [[f32; 4]; 16],
    pub rings: [[f32; 4]; 32],
    pub prints: [[f32; 4]; 12],
}

impl Default for Uniform {
    fn default() -> Self {
        Zeroable::zeroed()
    }
}

const COMMON: &str = include_str!("common.wgsl");
const FB_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The crust's texture keeps every smaller level down to one texel.
pub const CRUST_MIPS: u32 = M.trailing_zeros() + 1;

pub struct Render {
    uniform: wgpu::Buffer,
    env: wgpu::Texture,
    crust: wgpu::Texture,
    frame_pipe: wgpu::RenderPipeline,
    film_pipe: wgpu::RenderPipeline,
    frame_bind: wgpu::BindGroup,
    film_bgl: wgpu::BindGroupLayout,
    fb: Option<([u32; 2], wgpu::TextureView, wgpu::BindGroup)>,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn tex(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

const UNIFORM: wgpu::BindingType = wgpu::BindingType::Buffer {
    ty: wgpu::BufferBindingType::Uniform,
    has_dynamic_offset: false,
    min_binding_size: None,
};

fn pipeline(
    gpu: &Gpu,
    label: &str,
    body: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, &format!("{COMMON}\n{body}"));
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn texture(gpu: &Gpu, label: &str, size: [u32; 2], mips: u32) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FB_FORMAT,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn write(gpu: &Gpu, t: &wgpu::Texture, level: u32, size: [u32; 2], data: &[u8]) {
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: t,
            mip_level: level,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size[0] * 4),
            rows_per_image: Some(size[1]),
        },
        wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
    );
}

impl Render {
    pub fn new(gpu: &Gpu) -> Render {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("uyuni"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let env = texture(gpu, "uyuni sky", [sky::W as u32, sky::H as u32 * 2], 1);
        let crust = texture(gpu, "uyuni crust", [M as u32, M as u32], CRUST_MIPS);
        let senv = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("uyuni sky"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let scrust = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("uyuni crust"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let samp = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);
        let frame_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("uyuni frame"),
                entries: &[
                    entry(0, UNIFORM),
                    entry(1, tex(true)),
                    entry(2, tex(true)),
                    entry(3, samp),
                    entry(4, samp),
                ],
            });
        let film_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("uyuni film"),
                entries: &[entry(0, UNIFORM), entry(1, tex(false))],
            });
        let ev = env.create_view(&Default::default());
        let cv = crust.create_view(&Default::default());
        let frame_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uyuni frame"),
            layout: &frame_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&ev),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&cv),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&senv),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&scrust),
                },
            ],
        });
        Render {
            frame_pipe: pipeline(
                gpu,
                "uyuni frame",
                include_str!("frame.wgsl"),
                &frame_bgl,
                FB_FORMAT,
            ),
            film_pipe: pipeline(
                gpu,
                "uyuni film",
                include_str!("film.wgsl"),
                &film_bgl,
                gpu.format,
            ),
            uniform,
            env,
            crust,
            frame_bind,
            film_bgl,
            fb: None,
        }
    }

    /// The painted skies, once painted (sky.rs).
    pub fn sky(&self, gpu: &Gpu, texels: &[u8]) {
        if texels.len() == sky::W * sky::H * 2 * 4 {
            write(
                gpu,
                &self.env,
                0,
                [sky::W as u32, sky::H as u32 * 2],
                texels,
            );
        }
    }

    /// The crust and its smaller levels (salt.rs `texels`).
    pub fn crust(&self, gpu: &Gpu, levels: &[Vec<u8>]) {
        let mut n = M as u32;
        for (i, l) in levels.iter().enumerate().take(CRUST_MIPS as usize) {
            if l.len() == (n * n * 4) as usize {
                write(gpu, &self.crust, i as u32, [n, n], l);
            }
            n = (n / 2).max(1);
        }
    }

    /// The frame buffer's size for a screen: 512 lines, and as many picture elements across as keep them square.
    pub fn fb_size(screen: [u32; 2]) -> [u32; 2] {
        let w = (LINES as f32 * screen[0] as f32 / screen[1].max(1) as f32).round() as u32;
        [w.clamp(16, 2048), LINES]
    }

    fn fb(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.fb.as_ref().is_some_and(|f| f.0 == size) {
            return;
        }
        let t = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("uyuni frame buffer"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FB_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = t.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("uyuni film"),
            layout: &self.film_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        self.fb = Some((size, view, bind));
    }

    pub fn draw(&mut self, gpu: &Gpu, out: &wgpu::TextureView, u: &Uniform) {
        let size = [u.fb[0] as u32, u.fb[1] as u32];
        self.fb(gpu, size);
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let Some((_, view, film_bind)) = self.fb.as_ref() else {
            return;
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for (target, pipe, bind) in [
            (view, &self.frame_pipe, &self.frame_bind),
            (out, &self.film_pipe, film_bind),
        ] {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("uyuni"),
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
            p.set_pipeline(pipe);
            p.set_bind_group(0, bind, &[]);
            p.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
