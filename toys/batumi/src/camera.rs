//! The camera and the projector (`camera.wgsl`). The background board and the cels are photographed
//! together into an exposure only when a new drawing is due, twelve a second (the film was shot "on twos":
//! each drawing held for two of the film's 24 frames); every frame the projector shows the last exposure as
//! a print, with a grain, weave and flicker of its own 24 times a second.

use crate::raster::Sheet;
use toy_kit::Gpu;

/// One cel laid under the camera (`camera.wgsl`'s `Cel`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Cel {
    pub at: [f32; 2],
    pub half: [f32; 2],
    pub uv0: [f32; 2],
    pub uv1: [f32; 2],
    /// the sky's tone the haze goes toward, how far, the cel's opacity, its turn (rad)
    pub look: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct U {
    size: [f32; 2],
    t: f32,
    frame: f32,
    shadow: [[f32; 4]; 8],
    shade: [[f32; 4]; 2],
    print: [f32; 4],
}

/// The most cels one exposure lays.
pub const MAX_CELS: usize = 1200;

/// A texture from a sheet (tone premultiplied by cover, and cover), with its mip levels, so a drawing
/// photographed small stays a drawing.
fn sheet_texture(gpu: &Gpu, label: &str, s: &Sheet, mips: u32) -> wgpu::TextureView {
    let tex = gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: s.w as u32,
            height: s.h as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rg8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut level: Vec<[f32; 2]> = s.px.iter().map(|p| [p[0] * p[1], p[1]]).collect();
    let (mut w, mut h) = (s.w, s.h);
    for m in 0..mips {
        let bytes: Vec<u8> = level
            .iter()
            .flat_map(|p| {
                [
                    (p[0].clamp(0.0, 1.0) * 255.0).round() as u8,
                    (p[1].clamp(0.0, 1.0) * 255.0).round() as u8,
                ]
            })
            .collect();
        write(gpu, &tex, m, [w, h], 2, &bytes);
        if m + 1 < mips {
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            let mut next = vec![[0.0f32; 2]; nw * nh];
            for y in 0..nh {
                for x in 0..nw {
                    let mut acc = [0.0; 2];
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let p = level[((2 * y + dy).min(h - 1)) * w + (2 * x + dx).min(w - 1)];
                        acc[0] += p[0] * 0.25;
                        acc[1] += p[1] * 0.25;
                    }
                    next[y * nw + x] = acc;
                }
            }
            level = next;
            w = nw;
            h = nh;
        }
    }
    tex.create_view(&Default::default())
}

fn write(gpu: &Gpu, tex: &wgpu::Texture, mip: u32, size: [usize; 2], bpp: usize, bytes: &[u8]) {
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: mip,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some((size[0] * bpp) as u32),
            rows_per_image: Some(size[1] as u32),
        },
        wgpu::Extent3d {
            width: size[0] as u32,
            height: size[1] as u32,
            depth_or_array_layers: 1,
        },
    );
}

/// The one bind group layout every pass uses: the uniforms, a texture and its sampler.
fn bind_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("batumi"),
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
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
}

pub struct Camera {
    size: [u32; 2],
    ubuf: wgpu::Buffer,
    cels: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    board_pipe: wgpu::RenderPipeline,
    cel_pipe: wgpu::RenderPipeline,
    print_pipe: wgpu::RenderPipeline,
    exposure: wgpu::TextureView,
    to_print: wgpu::BindGroup,
    board: Option<wgpu::BindGroup>,
    drawings: wgpu::BindGroup,
    airbrushed: wgpu::BindGroup,
    srgb: bool,
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2], drawings: &Sheet, airbrushed: &Sheet) -> Camera {
        let shader = gpu.shader("batumi camera", include_str!("camera.wgsl"));
        let layout = bind_layout(gpu);
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("batumi u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let cels = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("batumi cels"),
            size: (MAX_CELS * std::mem::size_of::<Cel>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let exp = wgpu::TextureFormat::Rgba8Unorm;
        let pl = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("batumi"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let full = |label: &str, fs: &str, format: wgpu::TextureFormat| {
            pipeline(gpu, &pl, &shader, label, ("vs_full", fs), format, None, &[])
        };
        let board_pipe = full("batumi board", "fs_board", exp);
        let print_pipe = full("batumi print", "fs_print", gpu.format);
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2, 4 => Float32x4];
        let cel_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Cel>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attrs,
        };
        let cel_pipe = pipeline(
            gpu,
            &pl,
            &shader,
            "batumi cels",
            ("vs_cel", "fs_cel"),
            exp,
            Some(Gpu::over()),
            &[Some(cel_layout)],
        );
        let mips = 4;
        let drawings = sheet_texture(gpu, "batumi drawings", drawings, mips);
        let airbrushed = sheet_texture(gpu, "batumi airbrushed cels", airbrushed, 3);
        let bind = |view: &wgpu::TextureView| bind(gpu, &layout, &ubuf, view, &sampler);
        let drawings = bind(&drawings);
        let airbrushed = bind(&airbrushed);
        let exposure = target(gpu, size);
        let to_print = bind(&exposure);
        Camera {
            size,
            ubuf,
            cels,
            layout,
            sampler,
            board_pipe,
            cel_pipe,
            print_pipe,
            exposure,
            to_print,
            board: None,
            drawings,
            airbrushed,
            srgb: gpu.format.is_srgb(),
        }
    }

    /// The painted board, once it's done (or painted again for a new screen).
    pub fn set_board(&mut self, gpu: &Gpu, w: usize, h: usize, texels: &[u8]) {
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("batumi board"),
            size: wgpu::Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        write(gpu, &tex, 0, [w, h], 2, texels);
        let view = tex.create_view(&Default::default());
        self.board = Some(bind(gpu, &self.layout, &self.ubuf, &view, &self.sampler));
    }

    /// A new screen: a new exposure to photograph into.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.size {
            self.size = size;
            self.exposure = target(gpu, size);
            self.to_print = bind(gpu, &self.layout, &self.ubuf, &self.exposure, &self.sampler);
        }
    }

    pub fn has_board(&self) -> bool {
        self.board.is_some()
    }

    /// Photographs the board, the shadows and the cels (`clouds` from the airbrushed sheet first, then
    /// `birds` from the drawings) into the exposure.
    pub fn expose(&self, gpu: &Gpu, shadows: &[[f32; 5]], clouds: &[Cel], birds: &[Cel]) {
        let Some(board) = &self.board else { return };
        let mut u = self.uniform(0.0, 0.0, [0.0; 4]);
        for (k, s) in shadows.iter().take(8).enumerate() {
            u.shadow[k] = [s[0], s[1], s[2], s[3]];
            u.shade[k / 4][k % 4] = s[4];
        }
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let nc = clouds.len().min(MAX_CELS);
        let nb = birds.len().min(MAX_CELS - nc);
        gpu.queue
            .write_buffer(&self.cels, 0, bytemuck::cast_slice(&clouds[..nc]));
        if nb > 0 {
            gpu.queue.write_buffer(
                &self.cels,
                (nc * std::mem::size_of::<Cel>()) as u64,
                bytemuck::cast_slice(&birds[..nb]),
            );
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("batumi exposure"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.exposure,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.board_pipe);
            pass.set_bind_group(0, board, &[]);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.cel_pipe);
            pass.set_vertex_buffer(0, self.cels.slice(..));
            if nc > 0 {
                pass.set_bind_group(0, &self.airbrushed, &[]);
                pass.draw(0..6, 0..nc as u32);
            }
            if nb > 0 {
                pass.set_bind_group(0, &self.drawings, &[]);
                pass.draw(0..6, nc as u32..(nc + nb) as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    fn uniform(&self, t: f32, frame: f32, print: [f32; 4]) -> U {
        U {
            size: [self.size[0] as f32, self.size[1] as f32],
            t,
            frame,
            shadow: [[0.0; 4]; 8],
            shade: [[0.0; 4]; 2],
            print,
        }
    }

    /// Projects the last exposure onto `target`: the print's frame `frame` (24 a second).
    pub fn project(&self, gpu: &Gpu, target: &wgpu::TextureView, t: f64, frame: u64, still: bool) {
        let weave = self.size[1] as f32 / 2556.0 * 2.2;
        let u = self.uniform(
            t as f32,
            (frame % 100_000) as f32,
            [
                if still { 0.0 } else { weave },
                if still { 0.0 } else { 0.05 },
                if self.srgb { 1.0 } else { 0.0 },
                if still { 1.0 } else { 0.0 },
            ],
        );
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("batumi print"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.print_pipe);
            pass.set_bind_group(0, &self.to_print, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn target(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("batumi exposure"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    ubuf: &wgpu::Buffer,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("batumi"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

#[allow(clippy::too_many_arguments)] // a pipeline is named by all of these; a struct would only rename them
fn pipeline(
    gpu: &Gpu,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    label: &str,
    entries: (&str, &str),
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    buffers: &[Option<wgpu::VertexBufferLayout>],
) -> wgpu::RenderPipeline {
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(entries.0),
                buffers,
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(entries.1),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
