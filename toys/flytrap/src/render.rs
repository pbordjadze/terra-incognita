//! The film, made the way a stencil-coloured print of 1910 was: first the black-and-white positive (the
//! photograph: every drawing's scene rendered in the greys orthochromatic stock gave it, with the lens's
//! shallow focus), then one stencil a colour, cut for that frame by hand along what is in it (simplified,
//! wandering a little from the outline, each frame cut anew) and laid over the print in register, only
//! nearly, the dye brushed through it by the velvet band in a flat, even wash. Drawn sixteen times a
//! second, the rate a cameraman cranked at; between drawings the last one stays on the screen.
//!
//! Passes: `print.wgsl` draws the background and the mesh at half size into three targets at once (the
//! print's grey and depth, and the six stencils as coverage); `stencil.wgsl` makes the frame at full size
//! from them (focus, grain, flicker, weave, dust, the dyes); a blit shows it.

use crate::mesh::Vert;
use crate::scene::Cam;
use toy_kit::Gpu;

/// Drawings a second (the cranking rate of the period: about sixteen).
pub const FPS: f64 = 16.0;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct U {
    /// full width, height; half width, height
    pub size: [f32; 4],
    /// focal length (px), centre x, y, the horizon's y
    pub cam: [f32; 4],
    /// the eye (xyz) and the film's seconds
    pub eye: [f32; 4],
    pub right: [f32; 4],
    pub up: [f32; 4],
    pub fwd: [f32; 4],
    /// the drawing's number, its exposure (flicker), the gate's weave (px)
    pub film: [f32; 4],
    /// each stencil's register error (px): carmine, green, blue, yellow, amber, gold
    pub reg: [[f32; 4]; 3],
    /// each dye's density this frame
    pub dens: [f32; 4],
    /// amber's and gold's, whether the target is sRGB, the focus (cm)
    pub dens2: [f32; 4],
    /// pixels a point, Reduce Motion, the wind
    pub misc: [f32; 4],
}

const PRINT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const MASK: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

struct Targets {
    print: wgpu::TextureView,
    mask0: wgpu::TextureView,
    mask1: wgpu::TextureView,
    depth: wgpu::TextureView,
    frame: wgpu::TextureView,
    comp_bind: wgpu::BindGroup,
    blit_bind: wgpu::BindGroup,
}

pub struct Film {
    pub size: [u32; 2],
    half: [u32; 2],
    t: Targets,
    bg_pipe: wgpu::RenderPipeline,
    mesh_pipe: wgpu::RenderPipeline,
    comp_pipe: wgpu::RenderPipeline,
    blit_pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    u_bind: wgpu::BindGroup,
    tex_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    vbuf: wgpu::Buffer,
    vcap: u64,
    /// The drawing last made.
    pub drawn: Option<i64>,
}

fn tex(gpu: &Gpu, label: &str, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::TextureView {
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
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn color_targets(gpu: &Gpu) -> [Option<wgpu::ColorTargetState>; 3] {
    let _ = gpu;
    [PRINT, MASK, MASK].map(|format| {
        Some(wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        })
    })
}

/// The uniform's layout, and the print's and stencils' textures' with their sampler.
fn layouts(gpu: &Gpu) -> (wgpu::BindGroupLayout, wgpu::BindGroupLayout) {
    let d = &gpu.device;
    let u_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("flytrap-u"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let tex_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("flytrap-tex"),
        entries: &[
            tex_entry(0),
            tex_entry(1),
            tex_entry(2),
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    (u_layout, tex_layout)
}

/// A pipeline drawing into the print and its stencils: the background (no depth write) or the mesh.
fn print_pipe(
    gpu: &Gpu,
    sh: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    (vs, fs): (&str, &str),
    buffers: &[Option<wgpu::VertexBufferLayout>],
    depth: bool,
) -> wgpu::RenderPipeline {
    let targets = color_targets(gpu);
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: sh,
                entry_point: Some(vs),
                buffers,
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(depth),
                depth_compare: Some(if depth {
                    wgpu::CompareFunction::Less
                } else {
                    wgpu::CompareFunction::Always
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: sh,
                entry_point: Some(fs),
                targets: &targets,
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Film {
    /// Made on a thread of its own, its pipelines compiled off the touch that opens the toy.
    pub fn later(gpu: &Gpu, size: [u32; 2]) -> toy_kit::later::Later<Film> {
        let gpu = gpu.clone();
        toy_kit::later::Later::new(move || Film::new(&gpu, size))
    }

    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Film {
        let d = &gpu.device;
        let (u_layout, tex_layout) = layouts(gpu);
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("flytrap-u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let u_bind = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("flytrap-u"),
            layout: &u_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let print_src = include_str!("print.wgsl");
        let comp_src = include_str!("stencil.wgsl");
        let print_sh = gpu.shader("flytrap-print", print_src);
        let comp_sh = gpu.shader("flytrap-stencil", comp_src);
        let pl = |layouts: &[&wgpu::BindGroupLayout]| {
            let l: Vec<Option<&wgpu::BindGroupLayout>> =
                layouts.iter().copied().map(Some).collect();
            d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("flytrap"),
                bind_group_layouts: &l,
                immediate_size: 0,
            })
        };
        let print_layout = pl(&[&u_layout]);
        let attrs = wgpu::vertex_attr_array![
            0 => Float32x3, 1 => Float32, 2 => Float32, 3 => Float32x2,
            4 => Float32, 5 => Float32, 6 => Float32
        ];
        let verts = [Some(wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vert>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &attrs,
        })];
        let bg_pipe = print_pipe(
            gpu,
            &print_sh,
            &print_layout,
            ("vs_full", "fs_bg"),
            &[],
            false,
        );
        let mesh_pipe = print_pipe(
            gpu,
            &print_sh,
            &print_layout,
            ("vs_mesh", "fs_mesh"),
            &verts,
            true,
        );
        let comp_pipe = full(gpu, &comp_sh, &pl(&[&u_layout, &tex_layout]), "fs_comp");
        let blit_pipe = full(gpu, &comp_sh, &pl(&[&u_layout, &tex_layout]), "fs_blit");
        let half = [size[0].div_ceil(2), size[1].div_ceil(2)];
        let t = Self::targets(gpu, &tex_layout, &sampler, size, half);
        let vcap = 1 << 20;
        let vbuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("flytrap-verts"),
            size: vcap,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Film {
            size,
            half,
            t,
            bg_pipe,
            mesh_pipe,
            comp_pipe,
            blit_pipe,
            ubuf,
            u_bind,
            tex_layout,
            sampler,
            vbuf,
            vcap,
            drawn: None,
        }
    }

    fn targets(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        size: [u32; 2],
        half: [u32; 2],
    ) -> Targets {
        let print = tex(gpu, "flytrap-print", half, PRINT);
        let mask0 = tex(gpu, "flytrap-mask0", half, MASK);
        let mask1 = tex(gpu, "flytrap-mask1", half, MASK);
        let depth = tex(gpu, "flytrap-depth", half, DEPTH);
        let frame = tex(gpu, "flytrap-frame", size, gpu.format);
        let bind = |a: &wgpu::TextureView, b: &wgpu::TextureView, c: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flytrap-tex"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(a),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(b),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(c),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            })
        };
        let comp_bind = bind(&print, &mask0, &mask1);
        let blit_bind = bind(&frame, &mask0, &mask1);
        Targets {
            print,
            mask0,
            mask1,
            depth,
            frame,
            comp_bind,
            blit_bind,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.half = [size[0].div_ceil(2), size[1].div_ceil(2)];
        self.t = Self::targets(gpu, &self.tex_layout, &self.sampler, size, self.half);
        self.drawn = None;
    }

    /// The uniform's camera part for `cam`.
    pub fn uniform(&self, cam: &Cam) -> U {
        let v4 = |v: [f32; 3], w: f32| [v[0], v[1], v[2], w];
        U {
            size: [
                self.size[0] as f32,
                self.size[1] as f32,
                self.half[0] as f32,
                self.half[1] as f32,
            ],
            cam: [cam.f, cam.cx, cam.cy, cam.horizon()],
            eye: v4(cam.eye, 0.0),
            right: v4(cam.right, 0.0),
            up: v4(cam.up, 0.0),
            fwd: v4(cam.fwd, 0.0),
            ..Default::default()
        }
    }

    /// Makes a drawing: the print and its stencils from `verts`, then the coloured frame.
    pub fn make(&mut self, gpu: &Gpu, u: &U, verts: &[Vert]) {
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(u));
        let bytes: &[u8] = bytemuck::cast_slice(verts);
        if bytes.len() as u64 > self.vcap {
            self.vcap = (bytes.len() as u64).next_power_of_two();
            self.vbuf = gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("flytrap-verts"),
                size: self.vcap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !bytes.is_empty() {
            gpu.queue.write_buffer(&self.vbuf, 0, bytes);
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let att = |view| {
                Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })
            };
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("flytrap-print"),
                color_attachments: &[att(&self.t.print), att(&self.t.mask0), att(&self.t.mask1)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.t.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_bind_group(0, &self.u_bind, &[]);
            rp.set_pipeline(&self.bg_pipe);
            rp.draw(0..3, 0..1);
            if !verts.is_empty() {
                rp.set_pipeline(&self.mesh_pipe);
                rp.set_vertex_buffer(0, self.vbuf.slice(..bytes.len() as u64));
                rp.draw(0..verts.len() as u32, 0..1);
            }
        }
        {
            let mut rp = pass(&mut enc, &self.t.frame, "flytrap-stencil");
            rp.set_pipeline(&self.comp_pipe);
            rp.set_bind_group(0, &self.u_bind, &[]);
            rp.set_bind_group(1, &self.t.comp_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Shows the last drawing on `out`.
    pub fn show(&self, gpu: &Gpu, out: &wgpu::TextureView) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, out, "flytrap-show");
            rp.set_pipeline(&self.blit_pipe);
            rp.set_bind_group(0, &self.u_bind, &[]);
            rp.set_bind_group(1, &self.t.blit_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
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

fn full(
    gpu: &Gpu,
    sh: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    entry: &str,
) -> wgpu::RenderPipeline {
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: sh,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: sh,
                entry_point: Some(entry),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
