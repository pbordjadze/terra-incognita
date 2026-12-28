//! The film: each frame is exposed onto a plate of its own (`PLATE`, a float texture, so light adds up as it
//! does on the emulsion) for as long as the shutter stays open, then printed (`print.wgsl`): the emulsion's
//! response that rolls the brightest light off toward white, its grain, the frame's small weave in the gate
//! and the lamp's flicker from one exposure to the next. A frame is exposed only when the film's next one is
//! due (24 a second); the print between holds it.

use bytemuck::{Pod, Zeroable};
use toy_kit::paint::Painter;
use toy_kit::Gpu;

const WGSL: &str = include_str!("print.wgsl");
const PLATE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct U {
    /// width, height (px), px a point, the frame's number
    screen: [f32; 4],
}

struct Face {
    size: [u32; 2],
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

pub struct Plate {
    pub painter: Painter,
    face: Option<Face>,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    print: wgpu::RenderPipeline,
    /// The film frame last exposed.
    pub frame: Option<i64>,
}

impl Plate {
    pub fn new(gpu: &Gpu) -> Plate {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("pendulum print u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("pendulum print"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("pendulum plate"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shader = gpu.shader("pendulum print", WGSL);
        let print = gpu.fullscreen_pipeline("pendulum print", &shader, &[&bgl], None);
        Plate {
            painter: Painter::with_format(gpu, PLATE),
            face: None,
            bgl,
            sampler,
            uniform,
            print,
            frame: None,
        }
    }

    fn face(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.face.as_ref().is_some_and(|f| f.size == size) {
            return;
        }
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("pendulum plate"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PLATE,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("pendulum print"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.uniform.as_entire_binding(),
                },
            ],
        });
        self.face = Some(Face { size, view, bind });
        self.frame = None;
    }

    /// Whether film frame `frame` still has to be exposed (a new size always does).
    pub fn due(&mut self, gpu: &Gpu, size: [u32; 2], frame: i64) -> bool {
        self.face(gpu, size);
        self.frame != Some(frame)
    }

    /// Exposes what the painter holds onto a fresh plate (when `expose`), then prints the plate onto `out`.
    pub fn print(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f32,
        frame: i64,
        expose: bool,
    ) {
        self.face(gpu, size);
        let Some(face) = &self.face else { return };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        if expose {
            self.painter
                .render(gpu, &mut enc, &face.view, size, Some([0.0, 0.0, 0.0, 0.0]));
            self.frame = Some(frame);
        }
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&U {
                screen: [size[0] as f32, size[1] as f32, ppp, (frame % 9973) as f32],
            }),
        );
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("pendulum print"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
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
            pass.set_pipeline(&self.print);
            pass.set_bind_group(0, &face.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
