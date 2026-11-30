//! The Quake through a Rutt/Etra scan processor (Steve Rutt and Bill Etra, New York, 1973), the way the
//! Vasulkas used theirs: a camera's video drives the vertical deflection of a black-and-white monitor's
//! raster, so "the brighter parts of the video 'pull' the raster lines upward" and "the raster forms a three
//! dimensional contour map where video brightness determines elevation"; waveforms from the oscillators
//! are summed into the same chain; the display, which cannot be recorded, is rescanned by a second camera
//! pointed at it, and that camera's monochrome signal is coloured in a colorizer's keyed levels
//! (SOURCES.md).
//!
//! Here the input camera looks at the Los Angeles basin's ground and lights (`data/la.png`), the
//! waveforms are the quake's waves (`quake.rs`), and the three stages are three passes (`scan.wgsl`):
//! `lines` (the deflection chain: a texel a sample of each line), `beam` (the tube and its phosphor) and
//! `rescan` (the second camera and the colorizer).

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// The uniform all three passes read (`U` in scan.wgsl).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Uniform {
    pub screen: [f32; 4],
    pub raster: [f32; 4],
    pub view: [f32; 4],
    pub sheet: [f32; 4],
    pub spot: [f32; 4],
    pub on: [f32; 4],
    pub ev: [[f32; 4]; EVENTS],
    pub evp: [[f32; 4]; EVENTS],
    pub alert: [f32; 4],
}

/// How many quakes the shader sums at once.
pub const EVENTS: usize = 8;

const COMMON: &str = include_str!("scan.wgsl");
const PHOSPHOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

enum Slot<'a> {
    Tex(&'a wgpu::TextureView),
    Samp(&'a wgpu::Sampler),
}

pub struct Scan {
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    sheet: wgpu::TextureView,
    site: wgpu::TextureView,
    lines_pipe: wgpu::RenderPipeline,
    beam_pipe: wgpu::RenderPipeline,
    rescan_pipe: wgpu::RenderPipeline,
    lines_bgl: wgpu::BindGroupLayout,
    two_bgl: wgpu::BindGroupLayout,
    one_bgl: wgpu::BindGroupLayout,
    sized: Option<Sized>,
}

/// What depends on the screen's size: the line texture, the two phosphors and the bind groups over them.
struct Sized {
    size: [u32; 2],
    lines: [u32; 2],
    lines_view: wgpu::TextureView,
    tubes: [wgpu::TextureView; 2],
    lines_bind: wgpu::BindGroup,
    /// beam reading tube `i`, writing the other; rescan reading tube `i`
    beam_bind: [wgpu::BindGroup; 2],
    rescan_bind: [wgpu::BindGroup; 2],
    /// the tube last written
    now: usize,
}

fn layout_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn tex_ty(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn layout(gpu: &Gpu, label: &str, rest: &[wgpu::BindingType]) -> wgpu::BindGroupLayout {
    let mut e = vec![layout_entry(
        0,
        wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
    )];
    for (i, t) in rest.iter().enumerate() {
        e.push(layout_entry(i as u32 + 1, *t));
    }
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &e,
        })
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    body: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, &format!("{COMMON}\n{body}"));
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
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

fn target(gpu: &Gpu, label: &str, size: [u32; 2]) -> wgpu::TextureView {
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
        format: PHOSPHOR,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn pass(
    enc: &mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    pipe: &wgpu::RenderPipeline,
    bind: &wgpu::BindGroup,
) {
    let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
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
    p.set_pipeline(pipe);
    p.set_bind_group(0, bind, &[]);
    p.draw(0..3, 0..1);
}

impl Scan {
    pub fn new(gpu: &Gpu, sheet: wgpu::TextureView, site: wgpu::TextureView) -> Scan {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("scan"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("scan sheet"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let lines_bgl = layout(
            gpu,
            "scan lines",
            &[
                tex_ty(true),
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                tex_ty(false),
            ],
        );
        let two_bgl = layout(gpu, "scan beam", &[tex_ty(false), tex_ty(false)]);
        let one_bgl = layout(gpu, "scan rescan", &[tex_ty(false)]);
        Scan {
            lines_pipe: pipeline(
                gpu,
                "quake lines",
                include_str!("lines.wgsl"),
                &lines_bgl,
                PHOSPHOR,
            ),
            beam_pipe: pipeline(
                gpu,
                "quake beam",
                include_str!("beam.wgsl"),
                &two_bgl,
                PHOSPHOR,
            ),
            rescan_pipe: pipeline(
                gpu,
                "quake rescan",
                include_str!("rescan.wgsl"),
                &one_bgl,
                gpu.format,
            ),
            uniform,
            sampler,
            sheet,
            site,
            lines_bgl,
            two_bgl,
            one_bgl,
            sized: None,
        }
    }

    fn bind(&self, gpu: &Gpu, bgl: &wgpu::BindGroupLayout, rest: &[Slot]) -> wgpu::BindGroup {
        let mut e = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: self.uniform.as_entire_binding(),
        }];
        for (i, s) in rest.iter().enumerate() {
            e.push(wgpu::BindGroupEntry {
                binding: i as u32 + 1,
                resource: match s {
                    Slot::Tex(v) => wgpu::BindingResource::TextureView(v),
                    Slot::Samp(s) => wgpu::BindingResource::Sampler(s),
                },
            });
        }
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scan"),
            layout: bgl,
            entries: &e,
        })
    }

    /// Makes (or keeps) what the screen's size and the raster need.
    fn sized(&mut self, gpu: &Gpu, size: [u32; 2], lines: [u32; 2]) {
        if let Some(s) = &self.sized {
            if s.size == size && s.lines == lines {
                return;
            }
        }
        let lines_view = target(gpu, "quake lines", lines);
        let tubes = [
            target(gpu, "quake tube a", size),
            target(gpu, "quake tube b", size),
        ];
        let lines_bind = self.bind(
            gpu,
            &self.lines_bgl,
            &[
                Slot::Tex(&self.sheet),
                Slot::Samp(&self.sampler),
                Slot::Tex(&self.site),
            ],
        );
        let beam_bind = [0, 1].map(|i| {
            self.bind(
                gpu,
                &self.two_bgl,
                &[Slot::Tex(&lines_view), Slot::Tex(&tubes[i])],
            )
        });
        let rescan_bind = [0, 1].map(|i| self.bind(gpu, &self.one_bgl, &[Slot::Tex(&tubes[i])]));
        self.sized = Some(Sized {
            size,
            lines,
            lines_view,
            tubes,
            lines_bind,
            beam_bind,
            rescan_bind,
            now: 0,
        });
    }

    /// One frame: the lines' deflections, the tube, the camera on it, into `out`. `lines` is the line
    /// texture's size (samples a line, lines).
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        size: [u32; 2],
        lines: [u32; 2],
        u: &Uniform,
    ) {
        self.sized(gpu, size, lines);
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let Some(s) = self.sized.as_mut() else {
            return;
        };
        let (from, to) = (s.now, 1 - s.now);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        pass(
            &mut enc,
            "quake lines",
            &s.lines_view,
            &self.lines_pipe,
            &s.lines_bind,
        );
        pass(
            &mut enc,
            "quake beam",
            &s.tubes[to],
            &self.beam_pipe,
            &s.beam_bind[from],
        );
        pass(
            &mut enc,
            "quake rescan",
            out,
            &self.rescan_pipe,
            &s.rescan_bind[to],
        );
        gpu.queue.submit([enc.finish()]);
        s.now = to;
    }
}
