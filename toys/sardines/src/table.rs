//! Lotte Reiniger's glass table, camera and print, as passes (table.wgsl): "Figures and backgrounds are laid out
//! on a glass table. A strong light from underneath makes the wire hinges, etc., disappear and throws up the
//! black figures in relief ... The camera hangs above this table ... After the first photograph, the figures are
//! moved into their next position, and the whole photographed again" (Reiniger, 1936). The backgrounds "are cut
//! from layers of transparent paper"; Bartosch's sea was "superimposed pieces of semitransparent tissue paper"
//! moved frame by frame; the release prints were black and white "with tinting and toning".
//!
//! So: an exposure is made only when the next frame is due (24 a second, as she shot), into a texture that holds
//! the light reaching the camera; the print pass shows that exposure on every screen refresh until the next.

use crate::figures::{Laid, Pieces};
use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Uniform {
    pub screen: [f32; 4],
    pub view: [f32; 4],
    pub look: [f32; 4],
    pub tint: [f32; 4],
    pub tone: [f32; 4],
    pub uv: [[f32; 4]; 16],
    pub bx: [[f32; 4]; 16],
}

impl Default for Uniform {
    fn default() -> Self {
        Zeroable::zeroed()
    }
}

const WGSL: &str = include_str!("table.wgsl");
const EXPOSURE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const CAP: usize = 8192;

pub struct Table {
    uniform: wgpu::Buffer,
    laid: wgpu::Buffer,
    bind0: wgpu::BindGroup,
    sheet_bind: wgpu::BindGroup,
    tex_bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    paper: wgpu::RenderPipeline,
    card: wgpu::RenderPipeline,
    print: wgpu::RenderPipeline,
    film: Option<Film>,
}

/// What depends on the screen's size: the exposure and the print's view of it.
struct Film {
    size: [u32; 2],
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

fn uniform_entry() -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn tex_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sardines tex"),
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
            ],
        })
}

struct Pipe<'a> {
    gpu: &'a Gpu,
    shader: &'a wgpu::ShaderModule,
    layouts: &'a [Option<&'a wgpu::BindGroupLayout>],
}

impl Pipe<'_> {
    fn make(
        &self,
        label: &str,
        vs: &str,
        fs: &str,
        format: wgpu::TextureFormat,
        blend: Option<wgpu::BlendState>,
        instanced: bool,
    ) -> wgpu::RenderPipeline {
        let dev = &self.gpu.device;
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: self.layouts,
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32, 4 => Float32];
        let buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Laid>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attrs,
        })];
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: self.shader,
                entry_point: Some(vs),
                buffers: if instanced { &buffers } else { &[] },
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: self.shader,
                entry_point: Some(fs),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}

/// Card on the glass: what was there, times what the card lets through; and in the alpha, the least light the
/// tissue's pieces leave (a minimum, so they do not stack).
fn stops_light() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::OneMinusSrc,
        operation: wgpu::BlendOperation::Add,
    };
    let a = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Min,
    };
    wgpu::BlendState { color: c, alpha: a }
}

impl Table {
    pub fn new(gpu: &Gpu, sheet: &wgpu::TextureView) -> Table {
        let dev = &gpu.device;
        let shader = gpu.shader("sardines table", WGSL);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("sardines u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let laid = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("sardines laid"),
            size: (CAP * std::mem::size_of::<Laid>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl0 = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sardines u"),
            entries: &[uniform_entry()],
        });
        let tex_bgl = tex_layout(gpu);
        let bind0 = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sardines u"),
            layout: &bgl0,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("sardines"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let sheet_bind = tex_bind(gpu, &tex_bgl, sheet, &sampler);
        let one = [Some(&bgl0)];
        let two = [Some(&bgl0), Some(&tex_bgl)];
        let p1 = Pipe {
            gpu,
            shader: &shader,
            layouts: &one,
        };
        let p2 = Pipe {
            gpu,
            shader: &shader,
            layouts: &two,
        };
        Table {
            paper: p1.make(
                "sardines paper",
                "vs_full",
                "fs_paper",
                EXPOSURE,
                None,
                false,
            ),
            card: p2.make(
                "sardines card",
                "vs_card",
                "fs_card",
                EXPOSURE,
                Some(stops_light()),
                true,
            ),
            print: p2.make(
                "sardines print",
                "vs_full",
                "fs_print",
                gpu.format,
                None,
                false,
            ),
            uniform,
            laid,
            bind0,
            sheet_bind,
            tex_bgl,
            sampler,
            film: None,
        }
    }

    fn film(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.film.as_ref().is_some_and(|f| f.size == size) {
            return;
        }
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("sardines exposure"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: EXPOSURE,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let bind = tex_bind(gpu, &self.tex_bgl, &view, &self.sampler);
        self.film = Some(Film { size, view, bind });
    }

    /// Whether an exposure of this size exists (a new size needs a new one at once).
    pub fn has_film(&self, size: [u32; 2]) -> bool {
        self.film.as_ref().is_some_and(|f| f.size == size)
    }

    /// Photographs the table: the paper, then the pieces laid on it.
    pub fn expose(&mut self, gpu: &Gpu, size: [u32; 2], u: &Uniform, laid: &[Laid]) {
        self.film(gpu, size);
        let Some(film) = &self.film else { return };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let n = laid.len().min(CAP);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.laid, 0, bytemuck::cast_slice(&laid[..n]));
        }
        let mut enc = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("sardines expose"),
            });
        {
            let mut pass = begin(&mut enc, &film.view, "sardines expose");
            pass.set_bind_group(0, &self.bind0, &[]);
            pass.set_pipeline(&self.paper);
            pass.draw(0..3, 0..1);
            if n > 0 {
                pass.set_pipeline(&self.card);
                pass.set_bind_group(1, &self.sheet_bind, &[]);
                pass.set_vertex_buffer(0, self.laid.slice(..));
                pass.draw(0..6, 0..n as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Shows the last exposure as the print does.
    pub fn print(&self, gpu: &Gpu, target: &wgpu::TextureView, u: &Uniform) {
        let Some(film) = &self.film else { return };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let mut enc = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("sardines print"),
            });
        {
            let mut pass = begin(&mut enc, target, "sardines print");
            pass.set_bind_group(0, &self.bind0, &[]);
            pass.set_bind_group(1, &film.bind, &[]);
            pass.set_pipeline(&self.print);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn tex_bind(
    gpu: &Gpu,
    bgl: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sardines tex"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

fn begin<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    label: &str,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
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
    })
}

/// The pieces' places for the shader.
pub fn pieces_into(u: &mut Uniform, p: &Pieces) {
    for (i, (uv, bx)) in p.uv.iter().zip(&p.bx).enumerate().take(16) {
        u.uv[i] = *uv;
        u.bx[i] = *bx;
    }
}
