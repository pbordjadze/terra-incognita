//! The animation stand: the rear sheet, the atlas of cut paper, the pieces laid over the sheet in
//! their layers each with the shadow the lamp throws of it, and the print. The stand is photographed
//! twelve times a second (a frame held for two of the projector's 24, as cut-out films were shot): the
//! pieces are laid out only when a new frame is due, and held until the next.

use crate::cut::{Atlas, SIDE};
use crate::xf::Inst;
use toy_kit::Gpu;

/// The most pieces (shadows included) one frame can lay; more are left off, never a crash.
pub const MAX_INST: usize = 14_000;
/// Frames a second the stand is photographed at.
pub const FPS: f64 = 12.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
pub struct Uniform {
    pub size: [f32; 2],
    pub ppp: f32,
    pub frame: f32,
    pub lamp: [f32; 4],
    pub ground: [f32; 4],
    pub garden: [f32; 4],
    pub tunnel: [[f32; 4]; 3],
}

pub struct Stage {
    sheet: wgpu::RenderPipeline,
    pieces: wgpu::RenderPipeline,
    print: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    tex: wgpu::Texture,
    inst: wgpu::Buffer,
    count: u32,
}

impl Stage {
    pub fn new(gpu: &Gpu) -> Stage {
        let dev = &gpu.device;
        let shader = gpu.shader("leafcutters stage", include_str!("stage.wgsl"));
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("leafcutters u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("leafcutters paper"),
            size: wgpu::Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let samp = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("leafcutters paper"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let inst = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("leafcutters pieces"),
            size: (MAX_INST * std::mem::size_of::<Inst>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (bgl, bind) = binding(dev, &uniform, &view, &samp);
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("leafcutters"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let make = |vs: &str, fs: &str, buffers: &[Option<wgpu::VertexBufferLayout>], blend| {
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vs),
                    buffers,
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: gpu.format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2, 4 => Float32x4, 5 => Float32x2, 6 => Float32x2, 7 => Float32x4];
        let vb = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Inst>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attrs,
        };
        Stage {
            sheet: make("vs_full", "fs_sheet", &[], None),
            pieces: make("vs_piece", "fs_piece", &[Some(vb)], Some(Gpu::over())),
            print: make("vs_full", "fs_print", &[], Some(Gpu::over())),
            bind,
            uniform,
            tex,
            inst,
            count: 0,
        }
    }

    /// Sends the atlas's changed tiles to the GPU (all of it the first time: pass `all`).
    pub fn upload(&self, gpu: &Gpu, atlas: &mut Atlas, all: bool) {
        let tiles: Vec<crate::cut::Tile> = if all {
            atlas.dirty.clear();
            vec![crate::cut::Tile {
                x: 0,
                y: 0,
                w: SIDE as u32,
                h: SIDE as u32,
            }]
        } else {
            std::mem::take(&mut atlas.dirty)
        };
        for t in tiles {
            if t.w == 0 || t.h == 0 {
                continue;
            }
            let offset = ((t.y as usize * SIDE + t.x as usize) * 4) as u64;
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: t.x,
                        y: t.y,
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &atlas.rgba,
                wgpu::TexelCopyBufferLayout {
                    offset,
                    bytes_per_row: Some((SIDE * 4) as u32),
                    rows_per_image: Some(t.h),
                },
                wgpu::Extent3d {
                    width: t.w,
                    height: t.h,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    /// Lays out a new frame's pieces (held until the next).
    pub fn lay(&mut self, gpu: &Gpu, pieces: &[Inst]) {
        let n = pieces.len().min(MAX_INST);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.inst, 0, bytemuck::cast_slice(&pieces[..n]));
        }
        self.count = n as u32;
    }

    /// Photographs the stand into `target`.
    pub fn render(&self, gpu: &Gpu, target: &wgpu::TextureView, u: &Uniform) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("leafcutters"),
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
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_pipeline(&self.sheet);
            pass.draw(0..3, 0..1);
            if self.count > 0 {
                pass.set_pipeline(&self.pieces);
                pass.set_vertex_buffer(0, self.inst.slice(..));
                pass.draw(0..6, 0..self.count);
            }
            pass.set_pipeline(&self.print);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// The one bind group: the uniform, the paper atlas and its sampler.
fn binding(
    dev: &wgpu::Device,
    uniform: &wgpu::Buffer,
    view: &wgpu::TextureView,
    samp: &wgpu::Sampler,
) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    };
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("leafcutters"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            entry(
                1,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(
                2,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    });
    let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("leafcutters"),
        layout: &bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(samp),
            },
        ],
    });
    (bgl, bind)
}
