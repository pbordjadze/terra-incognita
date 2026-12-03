//! The two things that make each frame, as Alassane made *La Mort de Gandji* at the National Film Board:
//! the drawing on paper photographed on the animation stand and held (`paper`: the river's colour, washed
//! on in gouache), and the ink drawn straight onto the film strip, frame by frame, over it (`ink`: the
//! pen lines that move, the figures, the scratches). `camera.wgsl` photographs the paper (the sky's
//! coloured card, the banks, the wash), lays the film's ink over it and prints the colour film: its grain,
//! its weave in the gate, the lamp's flicker, dust and a few short-lived scratches.

use toy_kit::later::Later;
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// What the print shader is told each frame.
#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Shot {
    pub size: [f32; 2],
    /// The frame (24 a second) and the drawing (12) numbers.
    pub frame: f32,
    pub drawing: f32,
    /// The far bank's top and its waterline, the near waterline (px).
    pub far_top: f32,
    pub far_shore: f32,
    pub near_shore: f32,
    /// The sky's card: 0 off-white, 1 blue, 2 purple, 3 red, fractions dissolving.
    pub season: f32,
    pub ppp: f32,
    /// 1 with Reduce Motion: no weave, no flicker.
    pub still: f32,
    /// How dark the sky is under a storm (0..1), and where (0..1 across).
    pub storm: f32,
    pub storm_x: f32,
    /// How low the water is (0 high, 1 lowest): the sandbanks show.
    pub low: f32,
    pub _pad: [f32; 3],
}

const SHADER: &str = include_str!("camera.wgsl");

pub struct Camera {
    pub paper: Layer,
    pub ink: Layer,
    pipe: Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    ubuf: wgpu::Buffer,
    sampler: wgpu::Sampler,
    pub size: [u32; 2],
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Camera {
        let size = [size[0].max(1), size[1].max(1)];
        let dev = &gpu.device;
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("floods camera"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex(1),
                tex(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("floods shot"),
            size: std::mem::size_of::<Shot>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("floods camera"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipe = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("floods camera", SHADER);
                gpu.fullscreen_pipeline("floods camera", &shader, &[&bgl], None)
            })
        };
        let paper = Layer::new(gpu, size);
        let ink = Layer::new(gpu, size);
        let bind = Self::bind(gpu, &bgl, &ubuf, &sampler, &paper, &ink);
        Camera {
            paper,
            ink,
            pipe,
            bgl,
            bind,
            ubuf,
            sampler,
            size,
        }
    }

    fn bind(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        ubuf: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        paper: &Layer,
        ink: &Layer,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("floods camera"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&paper.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&ink.view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// Whether the print's pipeline is made (it is made on a thread of its own: `Later`).
    pub fn ready(&mut self) -> bool {
        self.pipe.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        let size = [size[0].max(1), size[1].max(1)];
        if size == self.size {
            return;
        }
        self.paper = Layer::new(gpu, size);
        self.ink = Layer::new(gpu, size);
        self.bind = Self::bind(
            gpu,
            &self.bgl,
            &self.ubuf,
            &self.sampler,
            &self.paper,
            &self.ink,
        );
        self.size = size;
    }

    /// Photographs the paper with the ink over it and shows the print on `out`.
    pub fn print(&mut self, gpu: &Gpu, out: &wgpu::TextureView, shot: &Shot) {
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(shot));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("floods print"),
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
            rp.set_pipeline(self.pipe.wait());
            rp.set_bind_group(0, &self.bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
