//! Carving the blocks: every impression starts as nine blocks, one for each ink the printer will lay, cut
//! from the scene's shapes (`carve.wgsl`). Three textures hold them, three blocks each; the press
//! (`press.rs`) prints them onto the paper one at a time.
//!
//! Shapes are laid in layers, back to front; within a layer every "over" cut (a solid shape: the board, a
//! piece) comes first and hides what is beneath it in every block, then every "ink" cut (a line, a
//! character, a mark) adds only to its own blocks. So the board's lines go under the pieces, and a
//! piece's characters onto it.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// The nine blocks, by where they are kept: (texture, channel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// The key block: the black outlines and characters.
    Sumi,
    /// Pale ink: shadows, the pieces' sides.
    Usuzumi,
    /// Vermilion: promoted pieces' characters, marks.
    Beni,
    /// The board's yellow.
    Kaya,
    /// The pieces' boxwood.
    Tsuge,
    /// Indigo: the ground.
    Ai,
    /// Glue for the brass dust.
    Brass,
    /// The blind printing's height.
    Emboss,
    /// Dark wood: the piece stands.
    Shitan,
}

impl Block {
    fn slot(self) -> (usize, usize) {
        match self {
            Block::Sumi => (0, 0),
            Block::Usuzumi => (0, 1),
            Block::Beni => (0, 2),
            Block::Kaya => (1, 0),
            Block::Tsuge => (1, 1),
            Block::Ai => (1, 2),
            Block::Brass => (2, 0),
            Block::Emboss => (2, 1),
            Block::Shitan => (2, 2),
        }
    }
}

/// A shape's outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A box with rounded corners (radius, pixels).
    Box(f32),
    /// A shogi piece, its point toward its own -y.
    Piece,
    Oval,
    /// A piece's written face: its cell in the faces sheet (`faces.rs`).
    Face(u8),
    /// An arc round the shape's -y: `half` its radius and half its thickness, spanning this many radians
    /// each side.
    Arc(f32),
    /// A brush stroke along the shape's x, `half[1]` its first end's radius, the other end's this share
    /// of it.
    Taper(f32),
    /// A ring round the oval of `half`, this half thick (pixels): a ring of the wood's grain.
    Ring(f32),
    /// A fan's leaf: the band round the shape's -y of radius `half[0]`, half as wide as `half[1]`, cut
    /// straight along the sticks this many radians each side.
    Leaf(f32),
}

/// One cut, as the shader takes it.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Cut {
    pub center: [f32; 2],
    pub half: [f32; 2],
    /// angle, shape, param, soft
    pub a: [f32; 4],
    /// knife wobble, unused, bevel, fade
    pub b: [f32; 4],
    pub ink: [[f32; 4]; 3],
}

impl Cut {
    /// A shape at `center` (pixels), `half` its half size, turned `angle` (radians, clockwise on screen).
    pub fn new(shape: Shape, center: [f32; 2], half: [f32; 2], angle: f32) -> Cut {
        let (s, param) = match shape {
            Shape::Box(r) => (0.0, r),
            Shape::Piece => (1.0, 0.0),
            Shape::Oval => (2.0, 0.0),
            Shape::Face(c) => (3.0, c as f32),
            Shape::Arc(a) => (4.0, a),
            Shape::Taper(k) => (5.0, k),
            Shape::Ring(t) => (6.0, t),
            Shape::Leaf(a) => (7.0, a),
        };
        Cut {
            center,
            half,
            a: [angle, s, param, 0.8],
            ..Default::default()
        }
    }
    /// How much of a block's ink it leaves (0 to 1).
    pub fn ink(mut self, b: Block, v: f32) -> Cut {
        let (t, c) = b.slot();
        self.ink[t][c] = v;
        self
    }
    /// Its edge's softness, pixels.
    pub fn soft(mut self, px: f32) -> Cut {
        self.a[3] = px;
        self
    }
    /// Wiped as a bokashi: its ink full from its -y edge for `keep` of the way (0 to 1), then fading to
    /// nothing at its +y edge.
    pub fn fade(mut self, keep: f32) -> Cut {
        self.b[3] = keep.clamp(0.001, 0.999);
        self
    }
    /// Its edge as the knife cut it: wandering up to `px` pixels off true (a written face always a little).
    pub fn knife(mut self, px: f32) -> Cut {
        self.b[0] = px;
        self
    }
    /// A bevel `px` wide for the emboss block.
    pub fn bevel(mut self, px: f32) -> Cut {
        self.b[2] = px;
        self
    }
}

/// How a cut lays down.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lay {
    Over,
    Ink,
}

/// The layers, back to front.
pub const LAYERS: usize = 6;

/// The most cuts an impression has (past it the last are left out).
pub const MOST: usize = 2048;

/// The carving's pipelines and their layout: the slow part (the driver compiles the shader), made off the
/// frame (`toy_kit::later::Later`, from `Shogi::new`).
pub struct Pipes {
    over: wgpu::RenderPipeline,
    ink: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
}

impl Pipes {
    pub fn new(gpu: &Gpu) -> Pipes {
        let dev = &gpu.device;
        let shader = gpu.shader("shogi carve", include_str!("carve.wgsl"));
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("carve"),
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
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    2,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("carve"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        Pipes {
            over: pipeline(gpu, &shader, &layout, Gpu::over()),
            ink: pipeline(gpu, &shader, &layout, most()),
            bgl,
        }
    }
}

pub struct Carver {
    pub views: [wgpu::TextureView; 3],
    _textures: [wgpu::Texture; 3],
    size: [u32; 2],
    pipes: Pipes,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
    /// the cuts of the next impression, by layer and lay
    cuts: [[Vec<Cut>; 2]; LAYERS],
    all: Vec<Cut>,
}

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn targets(gpu: &Gpu, size: [u32; 2]) -> [wgpu::Texture; 3] {
    std::array::from_fn(|i| {
        gpu.texture(&wgpu::TextureDescriptor {
            label: Some(["blocks 0", "blocks 1", "blocks 2"][i]),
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
        })
    })
}

fn pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::PipelineLayout,
    blend: wgpu::BlendState,
) -> wgpu::RenderPipeline {
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4];
    let target = Some(wgpu::ColorTargetState {
        format: FORMAT,
        blend: Some(blend),
        write_mask: wgpu::ColorWrites::ALL,
    });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("carve"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Cut>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_main"),
                targets: &[target.clone(), target.clone(), target],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

/// An ink cut adds to what is there and never takes away.
fn most() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Max,
    };
    wgpu::BlendState { color: c, alpha: c }
}

impl Carver {
    /// `faces` is the faces sheet (`faces.rs`), `pipes` made beforehand.
    pub fn new(gpu: &Gpu, size: [u32; 2], faces: &wgpu::TextureView, pipes: Pipes) -> Carver {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("carve u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let buffer = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("cuts"),
            size: (MOST * std::mem::size_of::<Cut>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("carve"),
            layout: &pipes.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(faces),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let textures = targets(gpu, size);
        Carver {
            views: std::array::from_fn(|i| textures[i].create_view(&Default::default())),
            _textures: textures,
            size,
            pipes,
            bind,
            uniform,
            buffer,
            cuts: Default::default(),
            all: Vec::with_capacity(MOST),
        }
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// New blocks for a new screen size (the press must be bound to them again).
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        let textures = targets(gpu, size);
        self.views = std::array::from_fn(|i| textures[i].create_view(&Default::default()));
        self._textures = textures;
        self.size = size;
    }

    /// A cut for the next impression, in `layer` (held to the last).
    pub fn cut(&mut self, layer: usize, lay: Lay, c: Cut) {
        let l = &mut self.cuts[layer.min(LAYERS - 1)][usize::from(lay == Lay::Ink)];
        l.push(c);
    }

    /// A hash of every cut laid since the last carving (`hash(bytes, seed)` folded over them).
    pub fn signature(&self, hash: fn(&[u8], u64) -> u64) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325;
        for lays in &self.cuts {
            for cuts in lays {
                h = hash(bytemuck::cast_slice(cuts), h);
                h = hash(&(cuts.len() as u64).to_le_bytes(), h);
            }
        }
        h
    }

    /// Forgets the cuts laid (the picture hasn't changed: no carving).
    pub fn discard(&mut self) {
        for lays in &mut self.cuts {
            for cuts in lays {
                cuts.clear();
            }
        }
    }

    /// Carves every cut laid since the last carving into the blocks (and forgets them).
    pub fn carve(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, ppp: f32) {
        let size = self.size;
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, ppp, 0.0]),
        );
        self.all.clear();
        let mut ranges = [[(0u32, 0u32); 2]; LAYERS];
        for (l, lays) in self.cuts.iter_mut().enumerate() {
            for (k, cuts) in lays.iter_mut().enumerate() {
                let from = self.all.len();
                let room = MOST - from;
                self.all.extend(cuts.drain(..).take(room));
                ranges[l][k] = (from as u32, self.all.len() as u32);
            }
        }
        if !self.all.is_empty() {
            gpu.queue
                .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.all));
        }
        fn clear(v: &wgpu::TextureView) -> Option<wgpu::RenderPassColorAttachment<'_>> {
            Some(wgpu::RenderPassColorAttachment {
                view: v,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("carve"),
            color_attachments: &[
                clear(&self.views[0]),
                clear(&self.views[1]),
                clear(&self.views[2]),
            ],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        for r in ranges {
            for (k, (a, b)) in r.into_iter().enumerate() {
                if a == b {
                    continue;
                }
                pass.set_pipeline(if k == 0 {
                    &self.pipes.over
                } else {
                    &self.pipes.ink
                });
                pass.draw(0..6, a..b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laid_out_for_the_shader() {
        // center, half, a, b, three inks: the attributes' offsets 0, 8, 16, 32, 48, 64, 80
        assert_eq!(std::mem::size_of::<Cut>(), 96);
    }
}
