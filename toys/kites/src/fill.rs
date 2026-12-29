//! Flat paint: the opaque colour an inker's partner filled a cel with, from the back, inside the ink line.
//! Filled polygons (fans of triangles, in pixels from the top left), one flat colour each, drawn in one pass.
//! The kit's painter draws round strokes and discs; a cel's paint is flat areas, so this is its own.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vert {
    p: [f32; 2],
    c: [f32; 4],
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct O { @builtin(position) pos: vec4<f32>, @location(0) c: vec4<f32> };
@vertex fn vs_main(@location(0) p: vec2<f32>, @location(1) c: vec4<f32>) -> O {
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.c = c;
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> { return i.c; }
"#;

pub struct Fill {
    pipe: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    verts: Vec<Vert>,
}

impl Fill {
    pub fn new(gpu: &Gpu) -> Fill {
        let dev = &gpu.device;
        let shader = gpu.shader("kites fill", WGSL);
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kites fill u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kites fill"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kites fill"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kites fill"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kites fill"),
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
        Fill {
            pipe,
            bind,
            uniform,
            verts: Vec::new(),
        }
    }

    /// A polygon (convex, or a star about its first point), filled flat in straight colour `c`.
    pub fn poly(&mut self, pts: &[[f32; 2]], c: [f32; 4]) {
        if pts.len() < 3 || pts.iter().any(|p| !(p[0].is_finite() && p[1].is_finite())) {
            return;
        }
        let c = [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
        for i in 1..pts.len() - 1 {
            for p in [pts[0], pts[i], pts[i + 1]] {
                self.verts.push(Vert { p, c });
            }
        }
    }

    /// A polygon with a colour at each corner, blended between them: a graded wash.
    pub fn poly_shaded(&mut self, pts: &[[f32; 2]], cs: &[[f32; 4]]) {
        if pts.len() < 3
            || cs.len() < pts.len()
            || pts.iter().any(|p| !(p[0].is_finite() && p[1].is_finite()))
        {
            return;
        }
        let pre = |c: [f32; 4]| [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
        for i in 1..pts.len() - 1 {
            for j in [0, i, i + 1] {
                self.verts.push(Vert {
                    p: pts[j],
                    c: pre(cs[j]),
                });
            }
        }
    }

    /// A quadrilateral.
    pub fn quad(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2], col: [f32; 4]) {
        self.poly(&[a, b, c, d], col);
    }

    /// Draws (and forgets) the fills into `view` of `size` pixels, over what is there.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        clear: Option<[f64; 4]>,
    ) {
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, 0.0, 0.0]),
        );
        let buf = (!self.verts.is_empty()).then(|| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("kites fill"),
                    contents: bytemuck::cast_slice(&self.verts),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("kites fill"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: match clear {
                        Some(c) => wgpu::LoadOp::Clear(wgpu::Color {
                            r: c[0],
                            g: c[1],
                            b: c[2],
                            a: c[3],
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
        });
        if let Some(b) = &buf {
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, b.slice(..));
            pass.draw(0..self.verts.len() as u32, 0..1);
        }
        drop(pass);
        self.verts.clear();
    }
}
