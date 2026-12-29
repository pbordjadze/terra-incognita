//! The board's one full-screen pass with a uniform of its own: the kit's backdrop carries eight numbers, and
//! the painting needs both bulls, the score's dots and the dust (`SLOTS` vec4s). Its pipeline is made on a
//! thread of its own from `new` (`toy_kit::later::Later`), polled by the toy's `warm`.

use toy_kit::later::Later;
use toy_kit::Gpu;

/// vec4s in the uniform.
pub const SLOTS: usize = 48;

pub struct Canvas {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}

const VERTEX: &str = r#"
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
"#;

impl Canvas {
    pub fn new(gpu: &Gpu, label: &str, body: &str) -> Canvas {
        let src = format!(
            "struct U {{ s: array<vec4<f32>, {SLOTS}> }};\n@group(0) @binding(0) var<uniform> u: U;\n{VERTEX}\n{body}"
        );
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (SLOTS * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = {
            let (gpu, label) = (gpu.clone(), label.to_string());
            Later::new(move || {
                let shader = gpu.shader(&label, &src);
                gpu.fullscreen_pipeline(&label, &shader, &[&bgl], None)
            })
        };
        Canvas {
            pipeline,
            bind,
            uniform,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        data: &[[f32; 4]; SLOTS],
    ) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data[..]));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("giraffes-board"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_pipeline(self.pipeline.wait());
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
