//! The spray booth and the projector: each frame's stencils (`stencil.rs`) sprayed with their dyes by
//! `batik.wgsl` straight onto the screen. The stencils are laid once a frame of film (24 a second, as
//! Smith's frames were painted one by one) and the spray is set with them (`set`); every refresh in between
//! sprays the same stencils with the same settings (`project`), so the frame holds, with no film of its own
//! kept the screen's size.

use toy_kit::Gpu;

/// The dyes as they look with the projector's light through them (sRGB), by `stencil.rs`'s indices: the
/// old ground and the crusts nearly black, the colours of hot lava in the primaries Smith sprayed, an
/// ultramarine sea.
pub const PALETTE: [[f32; 3]; 16] = [
    [0.175, 0.160, 0.155], // ground: the older flows, umber-black
    [0.205, 0.188, 0.180], // ground, the other shade
    [0.085, 0.066, 0.100], // crust: black with violet
    [0.060, 0.085, 0.120], // crust: blue-black
    [0.215, 0.212, 0.240], // the fresh glassy skin, grey
    [0.420, 0.070, 0.070], // maroon: the last dull glow
    [0.700, 0.060, 0.120], // crimson
    [0.900, 0.160, 0.080], // vermilion
    [0.960, 0.470, 0.070], // orange
    [0.990, 0.820, 0.120], // yellow
    [1.000, 0.960, 0.800], // white-hot: the base nearly bare
    [0.120, 0.250, 0.640], // sea, ultramarine
    [0.070, 0.140, 0.420], // deep sea
    [0.920, 0.940, 0.950], // surf
    [0.140, 0.140, 0.150], // black sand
    [0.030, 0.030, 0.045], // wet
];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct U {
    size: [f32; 2],
    frame: f32,
    ppp: f32,
    off: [f32; 2],
    flicker: f32,
    calm: f32,
    pal: [[f32; 4]; 16],
}

pub struct Batik {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ubuf: wgpu::Buffer,
    bind: Option<wgpu::BindGroup>,
}

impl Batik {
    pub fn new(gpu: &Gpu) -> Batik {
        let shader = gpu.shader("pahoehoe-batik", include_str!("batik.wgsl"));
        let f = wgpu::ShaderStages::FRAGMENT;
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: f,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("pahoehoe-batik"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: f,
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
                        visibility: f,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let pipeline = gpu.fullscreen_pipeline("pahoehoe-batik", &shader, &[&layout], None);
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("pahoehoe-batik"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("pahoehoe-batik"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Batik {
            pipeline,
            layout,
            sampler,
            ubuf,
            bind: None,
        }
    }

    /// Forget the bind group (the stencil was made anew).
    pub fn rebind(&mut self) {
        self.bind = None;
    }

    /// Sets the spray for frame `frame` of `size` pixels, until the next frame is laid.
    #[allow(clippy::too_many_arguments)] // the frame's few facts, each a plain number
    pub fn set(
        &mut self,
        gpu: &Gpu,
        size: [u32; 2],
        frame: u32,
        ppp: f32,
        off: [f32; 2],
        flicker: f32,
        calm: bool,
    ) {
        let mut pal = [[0.0f32; 4]; 16];
        for (p, c) in pal.iter_mut().zip(PALETTE.iter()) {
            *p = [c[0], c[1], c[2], 1.0];
        }
        let u = U {
            size: [size[0] as f32, size[1] as f32],
            frame: (frame % 997) as f32, // kept small: the spray noise multiplies it, and f32 loses its pixels past a few million
            ppp,
            off,
            flicker,
            calm: if calm { 1.0 } else { 0.0 },
            pal,
        };
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
    }

    /// Sprays the frame from the stencil onto `target`, as `set`.
    pub fn project(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        stencil: &wgpu::TextureView,
        steam: &wgpu::TextureView,
        target: &wgpu::TextureView,
    ) {
        if self.bind.is_none() {
            self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("pahoehoe-batik"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.ubuf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(stencil),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(steam),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pahoehoe-batik"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
        pass.set_pipeline(&self.pipeline);
        if let Some(b) = &self.bind {
            pass.set_bind_group(0, b, &[]);
        }
        pass.draw(0..3, 0..1);
    }
}
