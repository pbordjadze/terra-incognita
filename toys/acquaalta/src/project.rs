//! The projector (`project.wgsl`): the décor's glass and the band's last two squares on the GPU, and the
//! one full-screen pass that throws them onto the screen together.

use bytemuck::{Pod, Zeroable};
use toy_kit::gpu::textures::{Pixels, Texture};
use toy_kit::Gpu;

use crate::band::N;
use crate::view;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Uniform {
    pub size: [f32; 2],
    pub scale: f32,
    pub time: f32,
    pub off: [f32; 2],
    pub mix_ab: f32,
    pub reduce: f32,
    pub jit_a: [f32; 2],
    pub jit_b: [f32; 2],
    pub lamp_bg: [f32; 4],
    pub lamp_fig: [f32; 4],
    pub sq: [f32; 4],
    pub misc: [f32; 4],
}

pub struct Projector {
    pipeline: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    bands: [wgpu::Texture; 2],
    /// bind groups with band 0 as A and 1 as B, and the other way round
    binds: [wgpu::BindGroup; 2],
    _slide: Texture,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn tex() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

impl Projector {
    pub fn new(gpu: &Gpu, slide: &Pixels) -> Projector {
        let slide = Texture::from_pixels(gpu, "acquaalta slide", slide, false);
        let bands = [0, 1].map(|k| {
            gpu.texture(&wgpu::TextureDescriptor {
                label: Some(if k == 0 {
                    "acquaalta band a"
                } else {
                    "acquaalta band b"
                }),
                size: wgpu::Extent3d {
                    width: N as u32,
                    height: N as u32,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        });
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("acquaalta projector"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("acquaalta"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("acquaalta projector"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                    entry(1, tex()),
                    entry(2, tex()),
                    entry(3, tex()),
                    entry(
                        4,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    ),
                ],
            });
        let views = bands.each_ref().map(|t| t.create_view(&Default::default()));
        let binds = [0usize, 1].map(|k| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("acquaalta projector"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&slide.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&views[k]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&views[1 - k]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            })
        });
        let shader = gpu.shader("acquaalta projector", include_str!("project.wgsl"));
        let pipeline = gpu.fullscreen_pipeline("acquaalta projector", &shader, &[&layout], None);
        Projector {
            pipeline,
            uniform,
            bands,
            binds,
            _slide: slide,
        }
    }

    /// Puts a painted square (RGBA8, N x N) into band slot `k`.
    pub fn upload(&self, gpu: &Gpu, k: usize, rgba: &[u8]) {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.bands[k],
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(N as u32 * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: N as u32,
                height: N as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Throws the décor and the band (`b` the newest slot, the other the one before) onto `target`.
    pub fn draw(&self, gpu: &Gpu, target: &wgpu::TextureView, b: usize, u: &Uniform) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("acquaalta projector"),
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
            // A is the older slot, B the newer
            pass.set_bind_group(0, &self.binds[1 - b], &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// The slide's row the cover keeps in view on a screen wider than a phone held upright: the walker's middle,
/// between her head (about 930) and her boots on the boards (about 1490), with the basilica's arcade above.
pub const FOCUS: f32 = 1210.0;

/// How the slide covers a screen of `size` pixels: its scale and offset (the slide's middle at the screen's).
/// Its `FOCUS` row at the screen's middle, as near as the slide's edges allow: on an upright phone that is the
/// slide's foot at the screen's foot, as painted; on an iPad a little sky more; on a phone on its side, an iPad on
/// its side and a desktop window the walker, where the foot alone showed only the boards and the water.
pub fn fit(size: [f32; 2]) -> (f32, [f32; 2]) {
    let s = (size[0] / view::SW).max(size[1] / view::SH);
    let foot = size[1] - view::SH * s;
    // (the slide covers the screen, so `foot` is never above 0)
    let y = (size[1] * 0.5 - FOCUS * s).clamp(foot.min(0.0), 0.0);
    let off = [(size[0] - view::SW * s) * 0.5, y];
    (s, off)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slide's rows `fit` shows on a screen of `w` x `h` pixels.
    fn rows(w: f32, h: f32) -> (f32, f32) {
        let (s, off) = fit([w, h]);
        (-off[1] / s, (h - off[1]) / s)
    }

    #[test]
    fn the_walker_stays_in_view_at_every_size() {
        // an iPhone SE, a Pro Max, a small Android, a phone on its side, an iPad both ways, a desktop window
        for (w, h) in [
            (750.0, 1334.0),
            (1320.0, 2868.0),
            (720.0, 1280.0),
            (1334.0, 750.0),
            (1640.0, 2360.0),
            (2360.0, 1640.0),
            (1440.0, 900.0),
        ] {
            let (top, foot) = rows(w, h);
            assert!(
                top >= -0.01 && foot <= view::SH + 0.01,
                "{w}x{h}: rows {top}..{foot} past the slide"
            );
            assert!(
                top < 1000.0 && foot > 1400.0,
                "{w}x{h}: rows {top}..{foot} miss the walker"
            );
        }
    }

    #[test]
    fn a_screen_with_no_size_yet_is_no_panic() {
        assert_eq!(fit([0.0, 0.0]), (0.0, [0.0, 0.0]));
    }

    #[test]
    fn upright_phones_keep_the_slide_foot_at_the_screen_foot() {
        for (w, h) in [(750.0, 1334.0), (720.0, 1280.0), (1320.0, 2868.0)] {
            let (_, foot) = rows(w, h);
            assert!((foot - view::SH).abs() < 0.01, "{w}x{h}: foot at {foot}");
        }
    }
}
