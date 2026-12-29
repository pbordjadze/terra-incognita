//! The camera over the stand, and the print: each exposure the board, its cut-outs and its chalk are drawn
//! as grey (`paper.wgsl`), shot and printed on `toy_kit::film` (`print.wgsl`, one cell a pixel), and every
//! frame shown the colourist's dye is multiplied over the print (`dye.wgsl`). Sixteen exposures a second, a
//! hand-cranked silent camera's speed, and the cut-outs moved for each.

use crate::dye::{Dye, DyeVert};
use crate::stand::{hash, Stand, Vert};
use toy_kit::film::Film;
use toy_kit::Gpu;

/// Exposures a second.
pub const HZ: f64 = 16.0;

/// A vertex and an index buffer that grow as needed and are written in place.
struct Mesh {
    v: Option<wgpu::Buffer>,
    i: Option<wgpu::Buffer>,
    n: u32,
}

impl Mesh {
    fn new() -> Mesh {
        Mesh {
            v: None,
            i: None,
            n: 0,
        }
    }

    fn load(&mut self, gpu: &Gpu, verts: &[u8], idx: &[u32]) {
        self.n = idx.len() as u32;
        if idx.is_empty() {
            return;
        }
        let ib: &[u8] = bytemuck::cast_slice(idx);
        let fit =
            |b: &Option<wgpu::Buffer>, n: usize| b.as_ref().is_some_and(|b| b.size() >= n as u64);
        if !fit(&self.v, verts.len()) {
            self.v = Some(gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("weaverants verts"),
                size: (verts.len().next_power_of_two().max(4096)) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if !fit(&self.i, ib.len()) {
            self.i = Some(gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("weaverants idx"),
                size: (ib.len().next_power_of_two().max(4096)) as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let (Some(v), Some(i)) = (&self.v, &self.i) {
            gpu.queue.write_buffer(v, 0, verts);
            gpu.queue.write_buffer(i, 0, ib);
        }
    }

    fn draw<'a>(&'a self, rp: &mut wgpu::RenderPass<'a>) {
        if let (Some(v), Some(i), true) = (&self.v, &self.i, self.n > 0) {
            rp.set_vertex_buffer(0, v.slice(..));
            rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..self.n, 0, 0..1);
        }
    }
}

struct Pass {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
}

fn pass(
    gpu: &Gpu,
    label: &str,
    wgsl: &str,
    attrs: &[wgpu::VertexAttribute],
    stride: u64,
    blend: wgpu::BlendState,
) -> Pass {
    let dev = &gpu.device;
    let shader = gpu.shader(label, wgsl);
    let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout: &bgl,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: ubuf.as_entire_binding(),
        }],
    });
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: attrs,
            })],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: gpu.format,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    });
    Pass { pipe, ubuf, bind }
}

pub struct Camera {
    paper: Pass,
    dye: Pass,
    stand: Mesh,
    wash: Mesh,
    film: Film,
    /// The colourist's sheet: the dye of the frame on show, multiplied over the print.
    sheet: Sheet,
    blit: wgpu::RenderPipeline,
    blit_layout: wgpu::BindGroupLayout,
    size: [u32; 2],
    ppp: f32,
    frame: f32,
}

struct Sheet {
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

fn sheet(gpu: &Gpu, layout: &wgpu::BindGroupLayout, size: [u32; 2]) -> Sheet {
    let view = gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("weaverants dye sheet"),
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
        })
        .create_view(&Default::default());
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("weaverants dye sheet"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(&view),
        }],
    });
    Sheet { view, bind }
}

fn blit(gpu: &Gpu, multiply: wgpu::BlendState) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
    let dev = &gpu.device;
    let shader = gpu.shader("weaverants dye blit", include_str!("dyeblit.wgsl"));
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("weaverants dye blit"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        }],
    });
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("weaverants dye blit"),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("weaverants dye blit"),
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
                format: gpu.format,
                blend: Some(multiply),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    });
    (pipe, bgl)
}

fn film(gpu: &Gpu, size: [u32; 2]) -> Film {
    let short = size[0].min(size[1]).max(1) as f32;
    Film::new(
        gpu,
        "weaverants print",
        include_str!("print.wgsl"),
        short,
        HZ,
        size,
    )
}

impl Camera {
    pub fn ready(&mut self) -> bool {
        self.film.ready()
    }

    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let pa = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x2];
        let da = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
        let multiply = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Dst,
                dst_factor: wgpu::BlendFactor::Zero,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::OVER,
        };
        let (blit, blit_layout) = blit(gpu, multiply);
        Camera {
            sheet: sheet(gpu, &blit_layout, size),
            blit,
            blit_layout,
            paper: pass(
                gpu,
                "weaverants paper",
                include_str!("paper.wgsl"),
                &pa,
                std::mem::size_of::<Vert>() as u64,
                Gpu::over(),
            ),
            dye: pass(
                gpu,
                "weaverants dye",
                include_str!("dye.wgsl"),
                &da,
                std::mem::size_of::<DyeVert>() as u64,
                Gpu::over(),
            ),
            stand: Mesh::new(),
            wash: Mesh::new(),
            film: film(gpu, size),
            size,
            ppp,
            frame: 0.0,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.film = film(gpu, size);
            self.sheet = sheet(gpu, &self.blit_layout, size);
            self.size = size;
        }
        self.ppp = ppp;
        self.film.drawn = None;
    }

    /// The exposure due at `t`, if a new one is.
    pub fn due(&self, t: f64) -> Option<i64> {
        self.film.due(t)
    }

    /// Exposure `d` of the stand as laid, printed, with its dye, onto `out`.
    pub fn expose(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        d: i64,
        stand: &Stand,
        dye: &Dye,
        steady: bool,
    ) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        self.stand
            .load(gpu, bytemuck::cast_slice(&stand.verts), &stand.idx);
        self.wash
            .load(gpu, bytemuck::cast_slice(&dye.verts), &dye.idx);
        let g = gate(d, self.ppp, size, steady);
        self.frame = (d % 10_000) as f32;
        gpu.queue.write_buffer(
            &self.paper.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, self.frame]),
        );
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = begin(&mut enc, &self.film.scene, Some(wgpu::Color::BLACK));
            rp.set_pipeline(&self.paper.pipe);
            rp.set_bind_group(0, &self.paper.bind, &[]);
            self.stand.draw(&mut rp);
        }
        self.film.read(gpu, &mut enc, d, g);
        gpu.queue.write_buffer(
            &self.dye.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, self.frame]),
        );
        {
            let mut rp = begin(&mut enc, &self.sheet.view, Some(wgpu::Color::WHITE));
            rp.set_pipeline(&self.dye.pipe);
            rp.set_bind_group(0, &self.dye.bind, &[]);
            self.wash.draw(&mut rp);
        }
        self.film.film(&mut enc, out);
        self.dye_pass(&mut enc, out);
        gpu.queue.submit([enc.finish()]);
    }

    /// The last exposure again (the projector shows each frame until the next).
    pub fn show(&mut self, gpu: &Gpu, out: &wgpu::TextureView) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.film.film(&mut enc, out);
        self.dye_pass(&mut enc, out);
        gpu.queue.submit([enc.finish()]);
    }

    fn dye_pass(&self, enc: &mut wgpu::CommandEncoder, out: &wgpu::TextureView) {
        let mut rp = begin(enc, out, None);
        rp.set_pipeline(&self.blit);
        rp.set_bind_group(0, &self.sheet.bind, &[]);
        rp.draw(0..3, 0..1);
    }
}

fn begin<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: Option<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("weaverants"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// What the gate and the lamp did to exposure `d`: the weave (px), the flicker, a scratch's place.
fn gate(d: i64, ppp: f32, size: [f32; 2], steady: bool) -> [f32; 4] {
    if steady {
        return [0.0, 0.0, 0.0, -1.0];
    }
    let f = d as f32;
    let weave = [
        (hash(f, 1.0) - 0.5) * 1.0 * ppp + 0.6 * ppp * (f * 0.19).sin(),
        (hash(f, 2.0) - 0.5) * 1.4 * ppp,
    ];
    let flicker = (hash(f, 3.0) - 0.5) * 0.03;
    let run = (d / 24) as f32;
    let scratch = if hash(run, 4.0) < 0.25 {
        size[0] * (0.1 + 0.8 * hash(run, 5.0)) + (f * 0.3).sin() * 4.0 * ppp
    } else {
        -1.0
    };
    [weave[0], weave[1], flicker, scratch]
}
