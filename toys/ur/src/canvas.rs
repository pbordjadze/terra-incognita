//! The picture's one pass on the GPU (`scene.wgsl`): the uniforms that place everything, and one texture
//! holding the board's inlay, the two seals' carved maps and the toy's player's in two poses, made at launch from `inlay.rs` and `seal.rs`.
//! Its pipeline is made off the frame (`toy_kit::later`), as the kit's backdrop's is.

use crate::{inlay, seal};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// The atlas: the board on top, the two seals' maps under it.
pub const ATLAS: [u32; 2] = [800, 896];
const SEAL_Y: [u32; 2] = [320, 608];
/// The toy's player's sealing, beside the seals: waiting, and his hand up (scene.wgsl's FIG_X, FIG_Y).
const FIG: [[u32; 2]; 2] = [[520, 320], [520, 608]];
/// Uniform rows (vec4 each), as scene.wgsl reads them.
pub const ROWS: usize = 64;

const SHADER: &str = include_str!("scene.wgsl");

pub struct Canvas {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    _atlas: wgpu::Texture,
}

/// The atlas's texels: the board as it is, each seal's depth in red.
pub fn atlas_texels() -> Vec<u8> {
    let [w, h] = [ATLAS[0] as usize, ATLAS[1] as usize];
    let mut out = vec![0u8; w * h * 4];
    let board = inlay::board();
    for y in 0..inlay::H {
        let src = &board[y * inlay::W * 4..(y + 1) * inlay::W * 4];
        out[y * w * 4..y * w * 4 + inlay::W * 4].copy_from_slice(src);
    }
    for (k, m) in [seal::Motif::Servant, seal::Motif::Lion].iter().enumerate() {
        let s = seal::cut(*m);
        for y in 0..seal::TALL {
            for x in 0..seal::AROUND {
                let i = ((SEAL_Y[k] as usize + y) * w + x) * 4;
                let d = (s.at(x, y) * 255.0).clamp(0.0, 255.0) as u8;
                out[i..i + 4].copy_from_slice(&[d, d, d, 255]);
            }
        }
    }
    for (k, at) in FIG.iter().enumerate() {
        let fig = seal::player(k == 1);
        for y in 0..seal::FIGURE[1] {
            for x in 0..seal::FIGURE[0] {
                let i = ((at[1] as usize + y) * w + at[0] as usize + x) * 4;
                let d = (fig.at(x, y) * 255.0).clamp(0.0, 255.0) as u8;
                out[i..i + 4].copy_from_slice(&[d, d, d, 255]);
            }
        }
    }
    out
}

impl Canvas {
    /// The atlas (the board, the two seals), uploaded once.
    fn atlas(gpu: &Gpu, texels: &[u8]) -> wgpu::Texture {
        let atlas = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ur atlas"),
            size: wgpu::Extent3d {
                width: ATLAS[0],
                height: ATLAS[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        toy_kit::budget::count((ATLAS[0] * ATLAS[1] * 4) as u64);
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &atlas,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            texels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(ATLAS[0] * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: ATLAS[0],
                height: ATLAS[1],
                depth_or_array_layers: 1,
            },
        );
        atlas
    }

    /// The uniforms, the atlas and its sampler, for the fragment shader.
    fn layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        let frag = wgpu::ShaderStages::FRAGMENT;
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ur"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: frag,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: frag,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: frag,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            })
    }

    pub fn new(gpu: &Gpu, texels: &[u8]) -> Canvas {
        let atlas = Self::atlas(gpu, texels);
        let view = atlas.create_view(&Default::default());
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ur atlas"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("ur uniforms"),
            size: (ROWS * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = Self::layout(gpu);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ur"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("ur scene", SHADER);
                gpu.fullscreen_pipeline("ur scene", &shader, &[&bgl], None)
            })
        };
        Canvas {
            pipeline,
            bind,
            uniform,
            _atlas: atlas,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    pub fn render(&mut self, gpu: &Gpu, target: &wgpu::TextureView, rows: &[[f32; 4]; ROWS]) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&rows[..]));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ur"),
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
            pass.set_pipeline(self.pipeline.wait());
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
