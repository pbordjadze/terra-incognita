//! Stencil colour, laid on the print after it is made, as Pathé coloured its prints by hand-cut
//! stencils: each flower's head cut out of a stencil for its colour, the dye brushed through onto the
//! toned print. The stencils are cut near to far on a neutral sheet (`stencil.wgsl`), then the sheet is
//! multiplied into the print (`brush.wgsl`); the ground, the sky and the figures keep the print's own
//! tone. The stencils sit a little off register, wandering a hair each drawing.

use crate::cut::hash;
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// A corner of a stencil's cut: where (px), and its dye (halved: 0.5 leaves the print as it is).
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Dye {
    pub pos: [f32; 2],
    pub col: [f32; 4],
}

/// The most corners of stencil a drawing.
pub const MAX_DYE: usize = 90_000;

const SHEET: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Stencil {
    cut: wgpu::RenderPipeline,
    brush: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    ubind: wgpu::BindGroup,
    blay: wgpu::BindGroupLayout,
    sheet: wgpu::TextureView,
    bbind: wgpu::BindGroup,
    mesh: Option<(wgpu::Buffer, u32)>,
}

fn sheet(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("stencil sheet"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: SHEET,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn brush_bind(gpu: &Gpu, layout: &wgpu::BindGroupLayout, v: &wgpu::TextureView) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("brush"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(v),
        }],
    })
}

fn layout(gpu: &Gpu, ty: wgpu::BindingType, label: &str) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty,
                count: None,
            }],
        })
}

fn cut_pipe(gpu: &Gpu, ulay: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader("atacama stencil", include_str!("stencil.wgsl"));
    let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("stencil"),
        bind_group_layouts: &[Some(ulay)],
        immediate_size: 0,
    });
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("stencil"),
        layout: Some(&pl),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_dye"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Dye>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &attrs,
            })],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_dye"),
            targets: &[Some(wgpu::ColorTargetState {
                format: SHEET,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Stencil {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Stencil {
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stencil u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ulay = layout(
            gpu,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            "stencil u",
        );
        let ubind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stencil u"),
            layout: &ulay,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let blay = layout(
            gpu,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            "brush",
        );
        let shader = gpu.shader("atacama brush", include_str!("brush.wgsl"));
        // the dye multiplies the print, twice over: out = 2 · sheet · print
        let twice = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Dst,
                dst_factor: wgpu::BlendFactor::Src,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let brush = gpu.fullscreen_pipeline("atacama brush", &shader, &[&blay], Some(twice));
        let sheet = sheet(gpu, size);
        let bbind = brush_bind(gpu, &blay, &sheet);
        Stencil {
            cut: cut_pipe(gpu, &ulay),
            brush,
            ubuf,
            ubind,
            blay,
            sheet,
            bbind,
            mesh: None,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        self.sheet = sheet(gpu, size);
        self.bbind = brush_bind(gpu, &self.blay, &self.sheet);
    }

    /// The stencils cut for the drawings to come.
    pub fn load(&mut self, gpu: &Gpu, dye: &[Dye]) {
        if dye.is_empty() {
            self.mesh = None;
            return;
        }
        let v = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("stencils"),
                contents: bytemuck::cast_slice(dye),
                usage: wgpu::BufferUsages::VERTEX,
            });
        self.mesh = Some((v, dye.len() as u32));
    }

    /// Cuts the stencils for drawing `d` and brushes their dyes onto `print`.
    pub fn colour(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        print: &wgpu::TextureView,
        size: [f32; 2],
        ppp: f32,
        d: i64,
    ) {
        let Some((v, n)) = &self.mesh else {
            return;
        };
        // off register: a steady slip down and to the right, and a hair's wander each drawing
        let f = (d % 10_000) as f32;
        let off = [
            ppp * (1.2 + 0.8 * (hash(f, 11.0) - 0.5)),
            ppp * (0.8 + 0.8 * (hash(f, 12.0) - 0.5)),
        ];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], off[0], off[1]]),
        );
        {
            let mut rp = pass(enc, &self.sheet, "stencil", wgpu::LoadOp::Clear(NEUTRAL));
            rp.set_pipeline(&self.cut);
            rp.set_bind_group(0, &self.ubind, &[]);
            rp.set_vertex_buffer(0, v.slice(..));
            rp.draw(0..*n, 0..1);
        }
        let mut rp = pass(enc, print, "brush", wgpu::LoadOp::Load);
        rp.set_pipeline(&self.brush);
        rp.set_bind_group(0, &self.bbind, &[]);
        rp.draw(0..3, 0..1);
    }
}

const NEUTRAL: wgpu::Color = wgpu::Color {
    r: 0.5,
    g: 0.5,
    b: 0.5,
    a: 1.0,
};

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    label: &str,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// A stencil's cut: a star-shaped outline round `c` as a fan of triangles, in dye `col` (the
/// multiplier, 1 none), onto `out`, while there is room.
pub fn cut(out: &mut Vec<Dye>, c: [f32; 2], outline: &[[f32; 2]], col: [f32; 3]) {
    if outline.len() < 3 || out.len() + 3 * outline.len() > MAX_DYE {
        return;
    }
    let col = [col[0] * 0.5, col[1] * 0.5, col[2] * 0.5, 1.0];
    for k in 0..outline.len() {
        let b = outline[(k + 1) % outline.len()];
        for pos in [c, outline[k], b] {
            out.push(Dye { pos, col });
        }
    }
}
