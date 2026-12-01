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

/// A sheet ready for the GPU: tone premultiplied by cover, and cover, as bytes, with its mip levels built
/// on the CPU, so a drawing photographed small stays a drawing. Made in a warming slice of its own.
pub struct Mipped {
    levels: Vec<([usize; 2], Vec<u8>)>,
}

impl Mipped {
    pub fn of(s: &Sheet, mips: u32) -> Mipped {
        let mut m = Mipped::first(s);
        while m.levels() < mips as usize {
            m.mip();
        }
        m
    }
    /// The sheet's full-size level alone, made at once.
    pub fn first(s: &Sheet) -> Mipped {
        let mut m = Mipped::begin(s);
        m.first_rows(s, s.h);
        m
    }
    /// A sheet's full-size level, none of its rows made yet (a big sheet's are made a band at a time
    /// with `first_rows`, its mips with `mip_rows`).
    pub fn begin(s: &Sheet) -> Mipped {
        Mipped {
            levels: vec![([s.w, s.h], Vec::with_capacity(s.px.len() * 2))],
        }
    }
    /// Up to `rows` more of the sheet's rows into the full-size level; true once it is whole.
    pub fn first_rows(&mut self, s: &Sheet, rows: usize) -> bool {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        let first = &mut self.levels[0].1;
        let from = first.len() / 2 / s.w.max(1);
        let to = from.saturating_add(rows).min(s.h);
        for p in &s.px[from * s.w..to * s.w] {
            first.push(byte(p[0] * p[1]));
            first.push(byte(p[1]));
        }
        to >= s.h
    }
    /// Levels begun, the last perhaps not yet whole (`whole`).
    pub fn levels(&self) -> usize {
        self.levels.len()
    }
    /// Whether the last level begun has all its rows.
    pub fn whole(&self) -> bool {
        self.levels
            .last()
            .is_none_or(|([w, h], px)| px.len() == w * h * 2)
    }
    /// One more mip level, half the last one's size.
    pub fn mip(&mut self) {
        self.mip_rows(usize::MAX);
    }
    /// Up to `rows` rows of the next mip level, half the last whole one's size, begun if the last level
    /// is whole; true once the level being made is whole.
    pub fn mip_rows(&mut self, rows: usize) -> bool {
        if self.whole() {
            let [w, h] = self.levels[self.levels.len() - 1].0;
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            self.levels
                .push(([nw, nh], Vec::with_capacity(nw * nh * 2)));
        }
        let n = self.levels.len();
        let (made, making) = self.levels.split_at_mut(n - 1);
        let ([w, h], last) = &made[n - 2];
        let (w, h) = (*w, *h);
        let ([nw, nh], next) = &mut making[0];
        let (nw, nh) = (*nw, *nh);
        let from = next.len() / 2 / nw;
        let to = from.saturating_add(rows).min(nh);
        for y in from..to {
            let (r0, r1) = ((2 * y).min(h - 1) * w, (2 * y + 1).min(h - 1) * w);
            for x in 0..nw {
                let (c0, c1) = ((2 * x).min(w - 1), (2 * x + 1).min(w - 1));
                for ch in 0..2 {
                    let sum: u32 = [r0 + c0, r0 + c1, r1 + c0, r1 + c1]
                        .iter()
                        .map(|&i| last[i * 2 + ch] as u32)
                        .sum();
                    next.push(((sum + 2) / 4) as u8);
                }
            }
        }
        to >= nh
    }

    fn texture(&self, gpu: &Gpu, label: &str) -> wgpu::TextureView {
        let [w, h] = self.levels[0].0;
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: self.levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (m, (size, bytes)) in self.levels.iter().enumerate() {
            write(gpu, &tex, m as u32, *size, 2, bytes);
        }
        tex.create_view(&Default::default())
    }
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

/// The camera's three pipelines, made on a thread of their own from the toy's `new` (`toy_kit::later`):
/// a driver compiling them cold took 400 ms, more than a warming slice may.
pub fn pipes(gpu: &Gpu) -> toy_kit::later::Later<Pipes> {
    let gpu = gpu.clone();
    toy_kit::later::Later::new(move || {
        let mut pipes = Pipes::new(&gpu);
        while !pipes.step(&gpu) {}
        pipes
    })
}

/// The camera's three pipelines.
pub struct Pipes {
    shader: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    pl: wgpu::PipelineLayout,
    made: Vec<wgpu::RenderPipeline>,
}

impl Pipes {
    fn new(gpu: &Gpu) -> Pipes {
        let shader = gpu.shader("batumi camera", include_str!("camera.wgsl"));
        let layout = bind_layout(gpu);
        let pl = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("batumi"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        Pipes {
            shader,
            layout,
            pl,
            made: Vec::new(),
        }
    }

    /// Makes the next pipeline (the board's, the print's, the cels'); true once all three are made.
    fn step(&mut self, gpu: &Gpu) -> bool {
        let exp = wgpu::TextureFormat::Rgba8Unorm;
        let (pl, shader) = (&self.pl, &self.shader);
        let full = |label: &str, fs: &str, format: wgpu::TextureFormat| {
            pipeline(gpu, pl, shader, label, ("vs_full", fs), format, None, &[])
        };
        let next = match self.made.len() {
            0 => full("batumi board", "fs_board", exp),
            1 => full("batumi print", "fs_print", gpu.format),
            2 => {
                let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2, 4 => Float32x4];
                let cel_layout = wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Cel>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                };
                pipeline(
                    gpu,
                    pl,
                    shader,
                    "batumi cels",
                    ("vs_cel", "fs_cel"),
                    exp,
                    Some(Gpu::over()),
                    &[Some(cel_layout)],
                )
            }
            _ => return true,
        };
        self.made.push(next);
        self.made.len() == 3
    }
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
    pub fn new(
        gpu: &Gpu,
        size: [u32; 2],
        pipes: Pipes,
        drawings: &Mipped,
        airbrushed: &Mipped,
    ) -> Camera {
        let Pipes {
            layout, mut made, ..
        } = pipes;
        let cel_pipe = made.pop().expect("the camera's pipelines are made");
        let print_pipe = made.pop().expect("the camera's pipelines are made");
        let board_pipe = made.pop().expect("the camera's pipelines are made");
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
        let drawings = drawings.texture(gpu, "batumi drawings");
        let airbrushed = airbrushed.texture(gpu, "batumi airbrushed cels");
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
    /// Photographs the board, then the birds `behind` the clouds (up in their bases), the clouds, and the
    /// other birds.
    pub fn expose(
        &self,
        gpu: &Gpu,
        shadows: &[[f32; 5]],
        behind: &[Cel],
        clouds: &[Cel],
        birds: &[Cel],
    ) {
        let Some(board) = &self.board else { return };
        let mut u = self.uniform(0.0, 0.0, [0.0; 4]);
        for (k, s) in shadows.iter().take(8).enumerate() {
            u.shadow[k] = [s[0], s[1], s[2], s[3]];
            u.shade[k / 4][k % 4] = s[4];
        }
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let nh = behind.len().min(MAX_CELS);
        let nc = clouds.len().min(MAX_CELS - nh);
        let nb = birds.len().min(MAX_CELS - nh - nc);
        let size = std::mem::size_of::<Cel>() as u64;
        for (at, cels) in [
            (0, &behind[..nh]),
            (nh, &clouds[..nc]),
            (nh + nc, &birds[..nb]),
        ] {
            if !cels.is_empty() {
                gpu.queue
                    .write_buffer(&self.cels, at as u64 * size, bytemuck::cast_slice(cels));
            }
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
            let (nh, nc, nb) = (nh as u32, nc as u32, nb as u32);
            if nh > 0 {
                pass.set_bind_group(0, &self.drawings, &[]);
                pass.draw(0..6, 0..nh);
            }
            if nc > 0 {
                pass.set_bind_group(0, &self.airbrushed, &[]);
                pass.draw(0..6, nh..nh + nc);
            }
            if nb > 0 {
                pass.set_bind_group(0, &self.drawings, &[]);
                pass.draw(0..6, nh + nc..nh + nc + nb);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn made_in_bands_the_mips_are_the_same() {
        let mut s = Sheet::new(37, 23);
        for (i, p) in s.px.iter_mut().enumerate() {
            *p = [(i % 7) as f32 / 6.0, (i % 5) as f32 / 4.0];
        }
        let whole = Mipped::of(&s, 4);
        let mut bands = Mipped::begin(&s);
        while !bands.first_rows(&s, 3) {}
        while !(bands.mip_rows(2) && bands.levels() >= 4) {}
        assert!(bands.whole());
        assert_eq!(whole.levels, bands.levels);
    }
}
