//! The brush and the canvas. Every mark in the toy is one stroke of a stiff brush loaded with acrylic
//! (`brush.wgsl`), laid on one canvas that is never wiped: each frame is painted over the one before, as Ezra
//! Wube paints his stop-action films on a single canvas, photographing it between. What moved is painted out
//! with the ground behind it and painted again where it is now, so the last frames show through a little.
//! (The brush is Hatchlings', `toys/hatchlings/src/brush.rs`, made to lay its strokes over what is there.)

use bytemuck::{Pod, Zeroable};
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// One stroke: the curve `a`..`b`..`c` in pixels (`b` pulls it), `w` its half width in pixels, `seed`
/// which bristles carry paint, `dry` how soon it runs out (0 loaded to the end, 1 dry by the middle),
/// `bristle` the bristles' spacing in points; `color` straight RGB and an opacity.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Stroke {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub c: [f32; 2],
    pub w: f32,
    pub seed: f32,
    pub dry: f32,
    pub bristle: f32,
    pub color: [f32; 4],
}

/// The most strokes laid in one pass: a longer list is laid in several.
pub const MOST: usize = 12_000;

/// The canvas, the pipeline that paints on it, and the strokes of the next pass.
pub struct Canvas {
    pub layer: Layer,
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
    pub strokes: Vec<Stroke>,
}

impl Canvas {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Canvas {
        let dev = &gpu.device;
        let shader = gpu.shader("crossing-brush", include_str!("brush.wgsl"));
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("brush u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let buffer = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("strokes"),
            size: (MOST * std::mem::size_of::<Stroke>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("brush"),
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
            label: Some("brush"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("brush"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32x4];
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("brush"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Stroke>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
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
        Canvas {
            layer: Layer::new(gpu, size),
            pipeline,
            bind,
            uniform,
            buffer,
            strokes: Vec::with_capacity(MOST),
        }
    }

    /// A new canvas for a new screen size (the pipeline kept); it must be primed again.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.layer.size {
            self.layer = Layer::new(gpu, size);
        }
    }

    /// Lays the strokes (and forgets them) on the canvas as it is, or on a fresh one primed with `ground`.
    /// Each pass is its own submission, so a list longer than `MOST` is laid in turn.
    pub fn paint(&mut self, gpu: &Gpu, ppp: f32, ground: Option<[f32; 3]>) {
        let size = self.layer.size;
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, ppp, 0.0]),
        );
        let mut first = true;
        let mut from = 0;
        while first || from < self.strokes.len() {
            let n = (self.strokes.len() - from).min(MOST);
            if n > 0 {
                gpu.queue.write_buffer(
                    &self.buffer,
                    0,
                    bytemuck::cast_slice(&self.strokes[from..from + n]),
                );
            }
            let load = match (first, ground) {
                (true, Some(g)) => wgpu::LoadOp::Clear(wgpu::Color {
                    r: g[0] as f64,
                    g: g[1] as f64,
                    b: g[2] as f64,
                    a: 1.0,
                }),
                _ => wgpu::LoadOp::Load,
            };
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("canvas"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layer.view,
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
            if n > 0 {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, self.buffer.slice(..));
                pass.draw(0..36, 0..n as u32);
            }
            drop(pass);
            gpu.queue.submit([enc.finish()]);
            from += n;
            first = false;
        }
        self.strokes.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laid_out_for_the_shader() {
        // a, b, c, (w, seed, dry, bristle), colour: the attributes' offsets 0, 8, 16, 24, 40
        assert_eq!(std::mem::size_of::<Stroke>(), 56);
    }
}
