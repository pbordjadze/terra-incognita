//! The camera and the film. Every pass of a frame adds its light to the same frame of negative (a float
//! texture nothing clears until the next frame is begun: `begin`), so where two passes overlap the light
//! sums, and where a matte held one out the earlier passes stay. Then the negative is developed and printed
//! (`develop.wgsl`): the stock's toe and shoulder, which turn a bright place's piled-up exposures into a
//! glow rather than a hard white, its grain new each frame, the print's own black, the gate's weave and the
//! lamp's flicker.

use toy_kit::paint::Painter;
use toy_kit::Gpu;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const WGSL: &str = include_str!("develop.wgsl");

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
pub struct Print {
    pub size: [f32; 2],
    /// the frame's number (its grain and dirt) and its seed
    pub frame: f32,
    pub seed: f32,
    /// the gate's weave (px) and the lamp's flicker (1 = none)
    pub weave: [f32; 2],
    pub flicker: f32,
    pub ppp: f32,
    /// 1 when the reader asked for less motion
    pub still: f32,
    pub _pad: [f32; 3],
}

pub struct Camera {
    size: [u32; 2],
    view: wgpu::TextureView,
    pub painter: Painter,
    pipeline: toy_kit::later::Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    /// a frame's first pass clears the negative
    fresh: bool,
}

fn layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    };
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("erebus print"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
            ],
        })
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Camera {
        let layout = layout(gpu);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("erebus print"),
            size: std::mem::size_of::<Print>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (view, bind) = target(gpu, size, &layout, &uniform);
        let (g, l) = (gpu.clone(), layout.clone());
        let pipeline = toy_kit::later::Later::new(move || {
            let shader = g.shader("erebus-develop", WGSL);
            g.fullscreen_pipeline("erebus-develop", &shader, &[&l], None)
        });
        Camera {
            size,
            view,
            painter: Painter::with_format(gpu, FORMAT),
            pipeline,
            bind,
            uniform,
            layout,
            fresh: true,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.size {
            self.size = size;
            let (view, bind) = target(gpu, size, &self.layout, &self.uniform);
            self.view = view;
            self.bind = bind;
        }
        self.fresh = true;
    }

    /// A new frame of negative: its first pass clears it.
    pub fn begin(&mut self) {
        self.fresh = true;
    }

    /// Exposes what the painter holds as one pass.
    pub fn expose(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder) {
        let clear = self.fresh.then_some([0.0, 0.0, 0.0, 0.0]);
        self.painter.render(gpu, enc, &self.view, self.size, clear);
        self.fresh = false;
    }

    /// Develops and prints the negative onto `out`.
    pub fn print(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        p: &Print,
    ) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(p));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("erebus print"),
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
        pass.set_pipeline(self.pipeline.wait());
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn target(
    gpu: &Gpu,
    size: [u32; 2],
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
) -> (wgpu::TextureView, wgpu::BindGroup) {
    let tex = gpu.texture(&wgpu::TextureDescriptor {
        label: Some("erebus negative"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = tex.create_view(&Default::default());
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("erebus print"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&view),
            },
        ],
    });
    (view, bind)
}
