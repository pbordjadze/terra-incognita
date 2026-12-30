//! The stand's camera: the map's sheets (`map.wgsl`, a kit `Field`) and the cut pieces over them
//! (`cut::Stand`, `paper.wgsl`) laid on the stand, shot at 24 exposures a second with the pieces moved every
//! second one (on twos, `lib.rs`), and printed (`print.wgsl`): a colour print of 1962, its grain new every
//! exposure, the frame weaving a little in the gate, the lamps' slight flicker.

use crate::cut::{Stand, Vert, MAX_VERTS};
use crate::map::View;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::Gpu;

/// Exposures a second.
pub const HZ: f64 = 24.0;
const MAX_IDX: usize = MAX_VERTS * 3;

pub struct Camera {
    field: Field,
    paper: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    verts: wgpu::Buffer,
    idx: wgpu::Buffer,
    count: u32,
    scene: wgpu::TextureView,
    print: Backdrop,
    size: [u32; 2],
    /// The exposure last printed and the drawing last laid.
    pub exposed: Option<i64>,
}

fn scene(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("aral stand"),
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
    .create_view(&Default::default())
}

fn printer(gpu: &Gpu, scene: &wgpu::TextureView) -> Backdrop {
    Backdrop::textured(gpu, "aral print", include_str!("print.wgsl"), scene)
}

fn paper(gpu: &Gpu) -> (wgpu::RenderPipeline, wgpu::Buffer, wgpu::BindGroup) {
    let dev = &gpu.device;
    let shader = gpu.shader("aral paper", include_str!("paper.wgsl"));
    let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
        label: Some("aral paper u"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("aral paper"),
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
        label: Some("aral paper"),
        layout: &bgl,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: ubuf.as_entire_binding(),
        }],
    });
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("aral paper"),
        bind_group_layouts: &[Some(&bgl)],
        immediate_size: 0,
    });
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
    let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("aral paper"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vert>() as u64,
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
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: gpu.format,
                blend: Some(Gpu::over()),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    });
    (pipe, ubuf, bind)
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2], grid: [u32; 2], cells: &[[f32; 4]]) -> Camera {
        let mut field = Field::new(gpu, "aral map", grid, include_str!("map.wgsl"), None);
        field.upload(gpu, cells);
        let (paper, ubuf, bind) = paper(gpu);
        let verts = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("aral stand verts"),
            size: (MAX_VERTS * std::mem::size_of::<Vert>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let idx = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("aral stand idx"),
            size: (MAX_IDX * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let size = [size[0].max(1), size[1].max(1)];
        let scene = scene(gpu, size);
        let print = printer(gpu, &scene);
        Camera {
            field,
            paper,
            ubuf,
            bind,
            verts,
            idx,
            count: 0,
            scene,
            print,
            size,
            exposed: None,
        }
    }

    /// Whether the map's and the print's pipelines are made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        let a = self.field.ready();
        let b = self.print.ready();
        a && b
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        let size = [size[0].max(1), size[1].max(1)];
        if size != self.size {
            self.scene = scene(gpu, size);
            self.print = printer(gpu, &self.scene);
            self.size = size;
        }
        self.exposed = None;
    }

    /// The exposure due at `t`.
    pub fn due(t: f64) -> i64 {
        (t.max(0.0) * HZ).floor() as i64
    }

    /// The stand as laid for the drawings to come.
    pub fn load(&mut self, gpu: &Gpu, stand: &Stand) {
        let n = stand.verts.len().min(MAX_VERTS);
        let m = stand.idx.len().min(MAX_IDX);
        let ok = stand.idx[..m].iter().all(|&i| (i as usize) < n);
        if n == 0 || m == 0 || !ok {
            self.count = 0;
            return;
        }
        gpu.queue
            .write_buffer(&self.verts, 0, bytemuck::cast_slice(&stand.verts[..n]));
        gpu.queue
            .write_buffer(&self.idx, 0, bytemuck::cast_slice(&stand.idx[..m - m % 3]));
        self.count = (m - m % 3) as u32;
    }

    /// Shoots the stand: the map's sheets with the sea at `levels`, then the pieces.
    pub fn shoot(&mut self, gpu: &Gpu, view: &View, levels: [f32; 4], drawing: i64) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let d = (drawing % 10_000) as f32;
        let p = BackdropParams {
            time: 0.0,
            scale: view.scale,
            center: view.center,
            p: [
                levels[0],
                levels[1],
                levels[2],
                levels[3],
                6.0 * view.ppp,
                view.ppp,
                d,
                0.0,
            ],
        };
        self.field
            .render(gpu, &mut enc, &self.scene, self.size, &p, true);
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[self.size[0] as f32, self.size[1] as f32, view.ppp, d]),
        );
        if self.count > 0 {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("aral pieces"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene,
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
            rp.set_pipeline(&self.paper);
            rp.set_bind_group(0, &self.bind, &[]);
            rp.set_vertex_buffer(0, self.verts.slice(..));
            rp.set_index_buffer(self.idx.slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..self.count, 0, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Prints exposure `e` of what is on the stand onto `out`. `steady` stills the weave and the flicker
    /// (Reduce Motion).
    pub fn print(&mut self, gpu: &Gpu, out: &wgpu::TextureView, e: i64, ppp: f32, steady: bool) {
        let f = (e % 10_000) as f32;
        let h = |a: f32, b: f32| crate::cut::hash(a, b);
        let (weave, flicker) = if steady {
            ([0.0, 0.0], 0.0)
        } else {
            (
                [
                    (h(f, 1.0) - 0.5) * 0.8 * ppp + 0.4 * ppp * (f * 0.19).sin(),
                    (h(f, 2.0) - 0.5) * 1.0 * ppp,
                ],
                // kept to ±1.2%: the whole frame's brightness changing 24 times a second must not count as
                // flashes (WCAG 2.3.1, toy_kit::flashes)
                (h(f, 3.0) - 0.5) * 0.024,
            )
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let p = BackdropParams {
            time: f,
            scale: 1.0,
            center: [self.size[0] as f32 * 0.5, self.size[1] as f32 * 0.5],
            p: [weave[0], weave[1], flicker, ppp, 0.0, 0.0, 0.0, 0.0],
        };
        self.print.render(gpu, &mut enc, out, self.size, &p);
        gpu.queue.submit([enc.finish()]);
        self.exposed = Some(e);
    }
}
