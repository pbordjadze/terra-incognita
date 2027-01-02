//! The press: the carved blocks printed onto paper (`press.wgsl`), one impression into a layer the frame
//! shows until the next. A new impression is pulled only when the picture changes; every move set down is
//! a new sheet, its blocks registered a little differently (`Press::new_sheet`).

use bytemuck::{Pod, Zeroable};
use toy_kit::layer::Layer;
use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Params {
    size: [f32; 2],
    ppp: f32,
    seed: f32,
    misc: [f32; 4],
    reg: [[f32; 4]; 5],
}

pub struct Press {
    pub sheet: Layer,
    pipes: Pipes,
    bind: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    params: Params,
}

/// How far a block may sit off the key block, points.
const SLIP: f32 = 0.9;

fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn unit(z: u64) -> f32 {
    (z >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
}

/// The press's pipeline and its layout, made off the frame as the carving's are (`carve::Pipes`).
pub struct Pipes {
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
}

impl Pipes {
    pub fn new(gpu: &Gpu) -> Pipes {
        let dev = &gpu.device;
        let shader = gpu.shader("shogi press", include_str!("press.wgsl"));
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
            label: Some("press"),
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
                tex(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline = gpu.fullscreen_pipeline("shogi press", &shader, &[&bgl], None);
        Pipes { pipeline, bgl }
    }
}

impl Press {
    pub fn new(gpu: &Gpu, size: [u32; 2], blocks: &[wgpu::TextureView; 3], pipes: Pipes) -> Press {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("press u"),
            size: std::mem::size_of::<Params>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let bind = Press::binding(gpu, &pipes.bgl, &uniform, &sampler, blocks);
        let mut p = Press {
            sheet: Layer::new(gpu, size),
            pipes,
            bind,
            sampler,
            uniform,
            params: Params::default(),
        };
        p.new_sheet(1, 3.0);
        p
    }

    fn binding(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        blocks: &[wgpu::TextureView; 3],
    ) -> wgpu::BindGroup {
        let e = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("press"),
            layout: bgl,
            entries: &[
                e(0, uniform.as_entire_binding()),
                e(1, wgpu::BindingResource::TextureView(&blocks[0])),
                e(2, wgpu::BindingResource::TextureView(&blocks[1])),
                e(3, wgpu::BindingResource::TextureView(&blocks[2])),
                e(4, wgpu::BindingResource::Sampler(sampler)),
            ],
        })
    }

    /// A new screen: a new sheet and the new blocks bound.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], blocks: &[wgpu::TextureView; 3]) {
        self.sheet = Layer::new(gpu, size);
        self.bind = Press::binding(gpu, &self.pipes.bgl, &self.uniform, &self.sampler, blocks);
    }

    /// A new sheet of paper: each block registered afresh against the key block (which stays put), `ppp`
    /// pixels a point.
    pub fn new_sheet(&mut self, n: u64, ppp: f32) {
        let mut reg = [[0.0f32; 4]; 5];
        for b in 1..9u64 {
            let z = mix(n.wrapping_mul(31).wrapping_add(b));
            let dx = unit(z) * SLIP * ppp;
            let dy = unit(mix(z)) * SLIP * ppp;
            let v = &mut reg[(b / 2) as usize];
            if b % 2 == 0 {
                v[0] = dx;
                v[1] = dy;
            } else {
                v[2] = dx;
                v[3] = dy;
            }
        }
        self.params.reg = reg;
        self.params.seed = (n % 977) as f32;
    }

    /// Pulls an impression of the blocks onto the sheet. `tilt`: how the sheet is turned to the light.
    pub fn pull(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, ppp: f32, tilt: f32) {
        let [w, h] = self.sheet.size;
        self.params.size = [w as f32, h as f32];
        self.params.ppp = ppp;
        self.params.misc = [0.0, 0.0, tilt, 0.0];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&self.params));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("press"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.sheet.view,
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
        pass.set_pipeline(&self.pipes.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
