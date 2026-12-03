//! The stand's camera. The background painting is laid on the stand once (`lay_background`, into its
//! own texture: it doesn't change between exposures), then for each drawing the cels are laid over it
//! (`expose`), and every frame shows the print of the last exposure (`show`, `print.wgsl`): 35 mm colour
//! negative printed on positive stock, its grain new each exposure at 24 a second, the frame weaving a
//! little in the gate, the lamp flickering a little, dust now and then.

use crate::stand::{Stand, Vert};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::Gpu;

struct Tex {
    tex: wgpu::Texture,
    view: wgpu::TextureView,
}

fn tex(gpu: &Gpu, label: &str, size: [u32; 2]) -> Tex {
    let tex = gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = tex.create_view(&Default::default());
    Tex { tex, view }
}

/// A vertex and index buffer that grows when it must and is otherwise written in place.
struct Mesh {
    v: Option<wgpu::Buffer>,
    i: Option<wgpu::Buffer>,
    n: u32,
}

impl Mesh {
    fn load(&mut self, gpu: &Gpu, st: &Stand) {
        self.n = st.idx.len() as u32;
        if self.n == 0 {
            return;
        }
        let vb = std::mem::size_of_val(st.verts.as_slice()) as u64;
        let ib = std::mem::size_of_val(st.idx.as_slice()) as u64;
        let grow = |b: &Option<wgpu::Buffer>, need: u64| b.as_ref().is_none_or(|b| b.size() < need);
        if grow(&self.v, vb) {
            self.v = Some(gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("iguacu stand"),
                size: (vb * 3 / 2).next_multiple_of(4),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if grow(&self.i, ib) {
            self.i = Some(gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("iguacu stand idx"),
                size: (ib * 3 / 2).next_multiple_of(4),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let (Some(v), Some(i)) = (&self.v, &self.i) {
            gpu.queue
                .write_buffer(v, 0, bytemuck::cast_slice(&st.verts));
            gpu.queue.write_buffer(i, 0, bytemuck::cast_slice(&st.idx));
        }
    }
}

pub struct Camera {
    pipe: toy_kit::later::Later<wgpu::RenderPipeline>,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    bg: Tex,
    scene: Tex,
    print: Backdrop,
    mesh: Mesh,
    pub size: [u32; 2],
    ppp: f32,
}

fn pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> toy_kit::later::Later<wgpu::RenderPipeline> {
    let dev = gpu.device.clone();
    let shader = gpu.shader("iguacu stand", include_str!("stand.wgsl"));
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("iguacu stand"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let format = gpu.format;
    toy_kit::later::Later::new(move || {
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("iguacu stand"),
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
                    format,
                    blend: Some(Gpu::over()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
    })
}

fn print(gpu: &Gpu, scene: &wgpu::TextureView) -> Backdrop {
    Backdrop::textured(gpu, "iguacu print", include_str!("print.wgsl"), scene)
}

impl Camera {
    pub fn ready(&mut self) -> bool {
        self.pipe.ready() & self.print.ready()
    }

    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let dev = &gpu.device;
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("iguacu stand u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("iguacu stand"),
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
            label: Some("iguacu stand"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let scene = tex(gpu, "iguacu scene", size);
        Camera {
            pipe: pipeline(gpu, &bgl),
            ubuf,
            bind,
            bg: tex(gpu, "iguacu background", size),
            print: print(gpu, &scene.view),
            scene,
            mesh: Mesh {
                v: None,
                i: None,
                n: 0,
            },
            size,
            ppp,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        self.ppp = ppp;
        if size != self.size {
            self.size = size;
            self.bg = tex(gpu, "iguacu background", size);
            self.scene = tex(gpu, "iguacu scene", size);
            self.print = print(gpu, &self.scene.view);
        }
    }

    fn lay(&mut self, gpu: &Gpu, st: &Stand, onto: Onto, d: i64) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, (d % 10_000) as f32]),
        );
        self.mesh.load(gpu, st);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let (view, load) = match onto {
            Onto::Board => (&self.bg.view, wgpu::LoadOp::Clear(wgpu::Color::WHITE)),
            Onto::Cels => {
                enc.copy_texture_to_texture(
                    self.bg.tex.as_image_copy(),
                    self.scene.tex.as_image_copy(),
                    wgpu::Extent3d {
                        width: self.size[0].max(1),
                        height: self.size[1].max(1),
                        depth_or_array_layers: 1,
                    },
                );
                (&self.scene.view, wgpu::LoadOp::Load)
            }
        };
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("iguacu stand"),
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
            });
            if let (Some(v), Some(i), true) = (&self.mesh.v, &self.mesh.i, self.mesh.n > 0) {
                rp.set_pipeline(self.pipe.wait());
                rp.set_bind_group(0, &self.bind, &[]);
                rp.set_vertex_buffer(0, v.slice(..));
                rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..self.mesh.n, 0, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The background painting, laid once on the board.
    pub fn lay_background(&mut self, gpu: &Gpu, st: &Stand) {
        self.lay(gpu, st, Onto::Board, 0);
    }

    /// Drawing `d`'s cels over the board.
    pub fn expose(&mut self, gpu: &Gpu, st: &Stand, d: i64) {
        self.lay(gpu, st, Onto::Cels, d);
    }

    /// The print of the last exposure on `out`: `p` is the gate's weave (px), the lamp's flicker, the
    /// exposure's number, pixels a point and whether anything moves (0 with Reduce Motion).
    pub fn show(&mut self, gpu: &Gpu, out: &wgpu::TextureView, t: f32, p: [f32; 8]) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let params = BackdropParams {
            time: t,
            scale: 1.0,
            center: [0.0, 0.0],
            p,
        };
        self.print.render(gpu, &mut enc, out, self.size, &params);
        gpu.queue.submit([enc.finish()]);
    }
}

enum Onto {
    Board,
    Cels,
}
