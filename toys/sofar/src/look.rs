//! The bench: the sea drawn as R. W. Wood photographed sound (1899-1900), by Toepler's method. For each
//! exposure the test field is laid out (`scene.wgsl`): a model of the sea round Bermuda, seen from above and
//! behind the whale, its depth a tank of heavy gas whose slopes bend light, its coasts, ships and whales cut
//! sheet metal; and in the air over it the density of every sound wave (the rings, the calls' fronts and
//! the zones where the deep channel brings them back up, read from the traced rays' top rows), the warm air
//! over each find, and the sparks. Then the bench makes the picture (`print.wgsl`): the illuminating
//! spark's light through the field and the lens to the knife edge, which lets past only what the field
//! bent its way, so each wave is a circle of light and shade on a dark ground; the dry plate's curve and
//! grain, and the plates printed in order on film and projected. The field is laid out at half the
//! screen's pixels (24 exposures a second) and the bench works at full size.

use crate::channel::{RH, RW};
use crate::sea;
use toy_kit::later::Later;
use toy_kit::Gpu;

/// The exposures a second.
pub const HZ: f64 = 24.0;
/// The uniform's vec4s (the scene's `U` in scene.wgsl).
pub const UNIFORM_VEC4S: usize = 58;

pub struct Look {
    pipes: Later<(wgpu::RenderPipeline, wgpu::RenderPipeline)>,
    ubuf: wgpu::Buffer,
    pbuf: wgpu::Buffer,
    scene_bind: wgpu::BindGroup,
    print_bind: Option<wgpu::BindGroup>,
    print_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    field: wgpu::Texture,
    scene: Option<(wgpu::TextureView, [u32; 2])>,
    shown: Option<i64>,
}

/// The field's four quantities are signed and small (densities), so it is kept in half floats.
const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

fn texture(
    gpu: &Gpu,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn upload(gpu: &Gpu, tex: &wgpu::Texture, bytes: &[u8], size: [u32; 2], bpp: u32) {
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: tex,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(size[0] * bpp),
            rows_per_image: Some(size[1]),
        },
        wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
    );
}

fn layout(gpu: &Gpu, label: &str, textures: u32) -> wgpu::BindGroupLayout {
    let mut entries = vec![wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }];
    entries.push(wgpu::BindGroupLayoutEntry {
        binding: 1,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    });
    for i in 0..textures {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 2 + i,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
    }
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &entries,
        })
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    wgsl: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, wgsl);
    let pl = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn pass(
    enc: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    pipe: &wgpu::RenderPipeline,
    bind: &wgpu::BindGroup,
) {
    let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("sofar"),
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
    rp.set_pipeline(pipe);
    rp.set_bind_group(0, bind, &[]);
    rp.draw(0..3, 0..1);
}

impl Look {
    pub fn new(gpu: &Gpu) -> Look {
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("sofar scene u"),
            size: (UNIFORM_VEC4S * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pbuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("sofar print u"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
        let s = sea::SIZE as u32;
        let chart = texture(
            gpu,
            "sofar sea",
            [s, s],
            wgpu::TextureFormat::Rg8Unorm,
            usage,
        );
        upload(gpu, &chart, sea::BYTES, [s, s], 2);
        let field = texture(
            gpu,
            "sofar rays",
            [RW as u32, RH as u32],
            wgpu::TextureFormat::R8Unorm,
            usage,
        );
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sofar"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let scene_layout = layout(gpu, "sofar scene", 2);
        let print_layout = layout(gpu, "sofar print", 1);
        let chart_view = chart.create_view(&Default::default());
        let field_view = field.create_view(&Default::default());
        let scene_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sofar scene"),
            layout: &scene_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&chart_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&field_view),
                },
            ],
        });
        let pipes = {
            let (gpu, sl, pl) = (gpu.clone(), scene_layout.clone(), print_layout.clone());
            Later::new(move || {
                let scene = pipeline(
                    &gpu,
                    "sofar scene",
                    include_str!("scene.wgsl"),
                    &sl,
                    SCENE_FORMAT,
                );
                let print = pipeline(
                    &gpu,
                    "sofar print",
                    include_str!("print.wgsl"),
                    &pl,
                    gpu.format,
                );
                (scene, print)
            })
        };
        Look {
            pipes,
            ubuf,
            pbuf,
            scene_bind,
            print_bind: None,
            print_layout,
            sampler,
            field,
            scene: None,
            shown: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    /// The rays of the water now switched on.
    pub fn rays(&mut self, gpu: &Gpu, cells: &[u8]) {
        if cells.len() == RW * RH {
            upload(gpu, &self.field, cells, [RW as u32, RH as u32], 1);
        }
        self.shown = None;
    }

    fn scene_target(&mut self, gpu: &Gpu, size: [u32; 2]) {
        let half = [size[0].div_ceil(2).max(1), size[1].div_ceil(2).max(1)];
        if self.scene.as_ref().is_some_and(|s| s.1 == half) {
            return;
        }
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let view =
            texture(gpu, "sofar field", half, SCENE_FORMAT, usage).create_view(&Default::default());
        self.print_bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sofar print"),
            layout: &self.print_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.pbuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        }));
        self.scene = Some((view, half));
        self.shown = None;
    }

    /// Exposure `d` of the table as `u` lays it (drawn once an exposure), printed onto `out`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        size: [u32; 2],
        d: i64,
        u: &[[f32; 4]],
        print: [f32; 8],
    ) {
        self.scene_target(gpu, size);
        let (scene, print_pipe) = {
            let p = self.pipes.wait();
            (p.0.clone(), p.1.clone())
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        if self.shown != Some(d) && u.len() == UNIFORM_VEC4S {
            gpu.queue
                .write_buffer(&self.ubuf, 0, bytemuck::cast_slice(u));
            if let Some((view, _)) = &self.scene {
                pass(&mut enc, view, &scene, &self.scene_bind);
            }
            self.shown = Some(d);
        }
        gpu.queue
            .write_buffer(&self.pbuf, 0, bytemuck::cast_slice(&print));
        if let Some(bind) = &self.print_bind {
            pass(&mut enc, out, &print_pipe, bind);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The next exposure is drawn afresh (a resize, a switch).
    pub fn redraw(&mut self) {
        self.shown = None;
    }
}
