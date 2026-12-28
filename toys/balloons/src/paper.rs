//! The Hubleys' process, the long way (SOURCES.md): a picture in wax crayon, then watercolour and black ink
//! over it, which the wax resists, so the crayon stays bright where the wash is dark; the far sky and the
//! near cel shot as two exposures, one over the other.
//!
//! Each exposure is two sheets painted by `toy_kit::paint`: the wash (each shape's pigment, opaque, where
//! it lies) and the wax (each crayon stroke's colour and how hard it was pressed). `paper.wgsl` lays them
//! on the paper: the wash pools dark at its edges and granulates, the ink of the night sky darkens all but
//! the wax, and the crayon catches only the paper's tooth, so a light stroke is broken and a hard one
//! solid. The tooth moves every other frame, as it does when every drawing is a new drawing.

use toy_kit::gpu::Gpu;
use toy_kit::later::Later;
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;

/// The sheets are painted at half the screen's pixels; the paper's tooth and grain are the screen's own.
pub const SHEET: u32 = 2;

/// What the paper pass is told (16 floats).
#[derive(Clone, Copy, Default)]
pub struct Light {
    /// 0 before dawn .. 1 the sun up.
    pub dawn: f32,
    /// The sun, pixels.
    pub sun: [f32; 2],
    /// The field's horizon and the inversion's top, pixels down the screen.
    pub ground: f32,
    pub inversion: f32,
    /// How dark the night's ink still is (0..1).
    pub ink: f32,
    /// A whole number that steps every other frame: the tooth's place.
    pub boil: f32,
}

/// One exposure: its wash and wax sheets, and what lays them on the frame.
pub struct Sheet {
    pub wash: Layer,
    pub wax: Layer,
    bind: wgpu::BindGroup,
}

pub struct Paper {
    pub far: Sheet,
    pub near: Sheet,
    pub wash: Painter,
    pub wax: Painter,
    /// The burners' light, added on the frame last (the cels lit from beneath).
    pub light: Painter,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    pipes: Later<[wgpu::RenderPipeline; 2]>,
    size: [u32; 2],
}

fn sheet_size(size: [u32; 2]) -> [u32; 2] {
    [(size[0] / SHEET).max(1), (size[1] / SHEET).max(1)]
}

impl Paper {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Paper {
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
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("paper"),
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
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("paper"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("paper"),
            size: 2 * 256,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipes = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("paper", include_str!("paper.wgsl"));
                [
                    gpu.fullscreen_pipeline("paper plate", &shader, &[&bgl], None),
                    gpu.fullscreen_pipeline("paper cel", &shader, &[&bgl], Some(Gpu::over())),
                ]
            })
        };
        let s = sheet_size(size);
        let far = Self::sheet(gpu, &bgl, &sampler, &uniform, 0, s);
        let near = Self::sheet(gpu, &bgl, &sampler, &uniform, 256, s);
        Paper {
            far,
            near,
            wash: Painter::new(gpu),
            wax: Painter::new(gpu),
            light: Painter::new(gpu),
            bgl,
            sampler,
            uniform,
            pipes,
            size,
        }
    }

    fn sheet(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        uniform: &wgpu::Buffer,
        offset: u64,
        size: [u32; 2],
    ) -> Sheet {
        let wash = Layer::new(gpu, size);
        let wax = Layer::new(gpu, size);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("paper"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: uniform,
                        offset,
                        size: std::num::NonZeroU64::new(64),
                    }),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&wash.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&wax.view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        });
        Sheet { wash, wax, bind }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    /// The sheets made again for a new screen size.
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.size {
            return;
        }
        self.size = size;
        let s = sheet_size(size);
        self.far = Self::sheet(gpu, &self.bgl, &self.sampler, &self.uniform, 0, s);
        self.near = Self::sheet(gpu, &self.bgl, &self.sampler, &self.uniform, 256, s);
    }

    /// The painters' shapes (pixels of the screen) into one exposure's sheets.
    pub fn paint_sheet(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, near: bool) {
        let (wash, wax) = if near {
            (&self.near.wash, &self.near.wax)
        } else {
            (&self.far.wash, &self.far.wax)
        };
        let s = wash.size;
        let clear = Some([0.0, 0.0, 0.0, 0.0]);
        self.wash.render(gpu, enc, &wash.view, s, clear);
        self.wax.render(gpu, enc, &wax.view, s, clear);
    }

    /// Both exposures on the frame, then the light.
    pub fn expose(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        l: &Light,
        ppp: f32,
    ) {
        let size = self.size;
        for (i, cel) in [0.0f32, 1.0].iter().enumerate() {
            let u: [f32; 16] = [
                size[0] as f32,
                size[1] as f32,
                l.boil,
                l.dawn,
                l.sun[0],
                l.sun[1],
                l.ground,
                ppp,
                l.ink,
                l.inversion,
                *cel,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ];
            gpu.queue
                .write_buffer(&self.uniform, 256 * i as u64, bytemuck::cast_slice(&u));
        }
        let pipes = self.pipes.wait();
        for (i, sheet) in [&self.far, &self.near].iter().enumerate() {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("paper"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipes[i]);
            pass.set_bind_group(0, &sheet.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        self.light.render(gpu, enc, target, size, None);
    }
}
