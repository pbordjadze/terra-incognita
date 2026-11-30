//! The brush: every mark in the toy is one stroke of a hard brush (the oil painter's bristle brush
//! Schwizgebel says he uses) loaded with acrylic gouache, laid on a cel in the order a painter lays them,
//! back to front (`brush.wgsl`). A drawing is a whole painting made afresh from nothing (`Cel`): the toy
//! paints one only when the next is due, and shows it until then, as a film shot on twos shows each cel
//! for two frames.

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

/// The most strokes in one drawing: what is past it is left out (the last laid, the nearest, first:
/// so the scene's build order puts what matters least at the end).
pub const MOST: usize = 14_000;

/// The cel a drawing is painted on, the pipeline that paints it, and the strokes of the next one.
pub struct Cel {
    pub layer: Layer,
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
    pub strokes: Vec<Stroke>,
}

impl Cel {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Cel {
        let dev = &gpu.device;
        let shader = gpu.shader("hatchlings-brush", include_str!("brush.wgsl"));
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
        Cel {
            layer: Layer::new(gpu, size),
            pipeline,
            bind,
            uniform,
            buffer,
            strokes: Vec::with_capacity(MOST),
        }
    }

    /// A new cel for a new screen size (the pipeline kept).
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.layer.size {
            self.layer = Layer::new(gpu, size);
        }
    }

    /// Paints the strokes (and forgets them) onto a cel cleared to `ground`, the card it lies on.
    pub fn paint(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, ppp: f32, ground: [f32; 3]) {
        let size = self.layer.size;
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, ppp, 0.0]),
        );
        let n = self.strokes.len().min(MOST);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.strokes[..n]));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cel"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.layer.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: ground[0] as f64,
                        g: ground[1] as f64,
                        b: ground[2] as f64,
                        a: 1.0,
                    }),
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
        self.strokes.clear();
    }

    /// Lays a stroke (dropped once the drawing is full).
    pub fn lay(&mut self, s: Stroke) {
        if self.strokes.len() < MOST {
            self.strokes.push(s);
        }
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
