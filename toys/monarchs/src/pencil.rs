//! The drawing, made as Back made his: each frame drawn whole in coloured pencil on frosted cels laid one
//! over another, and filmed. Here the cel stack is drawn into a picture (`canvas`): the far cel's marks,
//! a frosted cel over them (which pales and softens what is beneath, as the frosting does), the middle cel,
//! another, the near cel; a new picture twelve times a second (he drew on twos, twelve drawings a second),
//! every mark moved a little so the line boils. The flying monarchs are drawn over it twenty-four times a
//! second (fast movement he drew on ones). Every pixel of the target is the canvas, then them.

use crate::mark::Mark;
use std::ops::Range;
use toy_kit::Gpu;

/// The uniform (pencil.wgsl's `U`).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniform {
    pub screen: [f32; 4],
    pub origin: [f32; 4],
    pub sun: [f32; 4],
    pub veil: [f32; 4],
    pub paper: [f32; 4],
    pub cloud: [f32; 4],
    pub air: [f32; 4],
    pub droop: [[f32; 4]; 32],
}

/// The paper the cels lie on, under the camera.
pub const PAPER: [f32; 3] = [0.955, 0.945, 0.915];

/// Marks in a vertex buffer that grows as it needs to.
struct Marks {
    buf: Option<wgpu::Buffer>,
    cap: usize,
    label: &'static str,
}

impl Marks {
    fn new(label: &'static str) -> Marks {
        Marks {
            buf: None,
            cap: 0,
            label,
        }
    }
    fn upload(&mut self, gpu: &Gpu, marks: &[Mark]) {
        if marks.is_empty() {
            return;
        }
        if marks.len() > self.cap || self.buf.is_none() {
            self.room(gpu, marks.len() * 3 / 2);
        }
        self.write(gpu, 0, marks);
    }
    fn write(&mut self, gpu: &Gpu, at: usize, marks: &[Mark]) {
        if let Some(b) = &self.buf {
            let off = (at * std::mem::size_of::<Mark>()) as u64;
            gpu.queue.write_buffer(b, off, bytemuck::cast_slice(marks));
        }
    }
    fn room(&mut self, gpu: &Gpu, n: usize) {
        self.cap = n.max(1024);
        self.buf = Some(gpu.buffer(&wgpu::BufferDescriptor {
            label: Some(self.label),
            size: (self.cap * std::mem::size_of::<Mark>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
}

struct Canvas {
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
    size: [u32; 2],
}

pub struct Pencil {
    marks: wgpu::RenderPipeline,
    fly: wgpu::RenderPipeline,
    veil: wgpu::RenderPipeline,
    blit: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    canvas_bgl: wgpu::BindGroupLayout,
    canvas: Option<Canvas>,
    still: Marks,
    still_cels: [Range<u32>; 3],
    scene: Marks,
    /// The scene's marks: each cel's, then the beam's haze.
    scene_cels: [Range<u32>; 4],
    flying: Marks,
    flying_n: u32,
    /// The scene's marks gathered for upload, kept between drawings.
    gather: Vec<Mark>,
}

fn mark_pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    vs: &str,
) -> wgpu::RenderPipeline {
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32, 3 => Uint32, 4 => Uint32, 5 => Uint32];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("monarchs marks"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(vs),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Mark>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_mark"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(Gpu::over()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

impl Pencil {
    pub fn new(gpu: &Gpu) -> Pencil {
        let dev = &gpu.device;
        let shader = gpu.shader("monarchs pencil", include_str!("pencil.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("monarchs u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("monarchs u"),
            entries: &[layout_entry(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        });
        let canvas_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("monarchs canvas"),
            entries: &[layout_entry(
                0,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            )],
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("monarchs u"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("monarchs"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        Pencil {
            marks: mark_pipeline(gpu, &shader, &layout, "vs_mark"),
            fly: mark_pipeline(gpu, &shader, &layout, "vs_fly"),
            veil: gpu.fullscreen_pipeline_with(&shader, &[&bgl], "vs_full", "fs_veil", true),
            blit: gpu.fullscreen_pipeline_with(
                &shader,
                &[&bgl, &canvas_bgl],
                "vs_full",
                "fs_blit",
                false,
            ),
            ubuf,
            bind,
            canvas_bgl,
            canvas: None,
            still: Marks::new("monarchs grove"),
            still_cels: [0..0, 0..0, 0..0],
            scene: Marks::new("monarchs scene"),
            scene_cels: [0..0, 0..0, 0..0, 0..0],
            flying: Marks::new("monarchs flying"),
            flying_n: 0,
            gather: Vec::new(),
        }
    }

    /// Room for the grove's marks, laid once (`still_part` sends them); nothing is drawn of them till then.
    pub fn still_room(&mut self, gpu: &Gpu, n: usize, cels: [Range<u32>; 3]) {
        self.still.room(gpu, n);
        self.still_cels = cels;
    }

    /// Some of the grove's marks, from `at`.
    pub fn still_part(&mut self, gpu: &Gpu, at: usize, marks: &[Mark]) {
        self.still.write(gpu, at, marks);
    }

    /// This drawing's monarchs on the cels, and the haze.
    pub fn scene(&mut self, gpu: &Gpu, cels: &[Vec<Mark>; 3], haze: &[Mark]) {
        let mut all = std::mem::take(&mut self.gather);
        all.clear();
        for (i, c) in cels.iter().enumerate() {
            let a = all.len() as u32;
            all.extend_from_slice(c);
            self.scene_cels[i] = a..all.len() as u32;
        }
        let a = all.len() as u32;
        all.extend_from_slice(haze);
        self.scene_cels[3] = a..all.len() as u32;
        self.scene.upload(gpu, &all);
        self.gather = all;
    }

    pub fn flying(&mut self, gpu: &Gpu, marks: &[Mark]) {
        self.flying.upload(gpu, marks);
        self.flying_n = marks.len() as u32;
    }

    fn canvas(&mut self, gpu: &Gpu, size: [u32; 2]) -> bool {
        if self.canvas.as_ref().is_some_and(|c| c.size == size) {
            return false;
        }
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("monarchs canvas"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("monarchs canvas"),
            layout: &self.canvas_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        self.canvas = Some(Canvas { view, bind, size });
        true
    }

    /// Draws the frame: the cel stack into the canvas when `redraw` (or the size changed), then the canvas
    /// and the flying monarchs into `target`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        u: &Uniform,
        redraw: bool,
    ) {
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(u));
        let fresh = self.canvas(gpu, size);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        if redraw || fresh {
            self.cels(&mut enc);
        }
        let Some(canvas) = &self.canvas else { return };
        {
            let mut pass = begin(&mut enc, target, None);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_bind_group(1, &canvas.bind, &[]);
            pass.set_pipeline(&self.blit);
            pass.draw(0..3, 0..1);
            if let (Some(b), true) = (&self.flying.buf, self.flying_n > 0) {
                pass.set_pipeline(&self.fly);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..6, 0..self.flying_n);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The cel stack, back to front, a frosted cel between each.
    fn cels(&self, enc: &mut wgpu::CommandEncoder) {
        let Some(canvas) = &self.canvas else { return };
        let mut pass = begin(enc, &canvas.view, Some(PAPER));
        pass.set_bind_group(0, &self.bind, &[]);
        for cel in 0..3 {
            pass.set_pipeline(&self.marks);
            if let Some(b) = &self.still.buf {
                let r = self.still_cels[cel].clone();
                if !r.is_empty() {
                    pass.set_vertex_buffer(0, b.slice(..));
                    pass.draw(0..6, r);
                }
            }
            if let Some(b) = &self.scene.buf {
                let r = self.scene_cels[cel].clone();
                if !r.is_empty() {
                    pass.set_vertex_buffer(0, b.slice(..));
                    pass.draw(0..6, r);
                }
            }
            if cel < 2 {
                pass.set_pipeline(&self.veil);
                pass.draw(0..3, cel as u32..cel as u32 + 1);
            }
        }
        if let Some(b) = &self.scene.buf {
            let r = self.scene_cels[3].clone();
            if !r.is_empty() {
                pass.set_pipeline(&self.marks);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..6, r);
            }
        }
        // the light over it all: the shaft of sun and the clouds' shadows
        pass.set_pipeline(&self.veil);
        pass.draw(0..3, 2..3);
    }
}

fn begin<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: Option<[f32; 3]>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("monarchs"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: match clear {
                    Some(c) => wgpu::LoadOp::Clear(wgpu::Color {
                        r: c[0] as f64,
                        g: c[1] as f64,
                        b: c[2] as f64,
                        a: 1.0,
                    }),
                    None => wgpu::LoadOp::Load,
                },
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// A full-screen pipeline from named entry points (the kit's takes `vs_main`/`fs_main`).
trait Full {
    fn fullscreen_pipeline_with(
        &self,
        shader: &wgpu::ShaderModule,
        layouts: &[&wgpu::BindGroupLayout],
        vs: &str,
        fs: &str,
        blend: bool,
    ) -> wgpu::RenderPipeline;
}

impl Full for Gpu {
    fn fullscreen_pipeline_with(
        &self,
        shader: &wgpu::ShaderModule,
        layouts: &[&wgpu::BindGroupLayout],
        vs: &str,
        fs: &str,
        blend: bool,
    ) -> wgpu::RenderPipeline {
        let layouts: Vec<Option<&wgpu::BindGroupLayout>> =
            layouts.iter().copied().map(Some).collect();
        let layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("monarchs full"),
                bind_group_layouts: &layouts,
                immediate_size: 0,
            });
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("monarchs full"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: Some(vs),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: shader,
                    entry_point: Some(fs),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.format,
                        blend: blend.then(Gpu::over),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
    }
}
