//! The ULA on the GPU: the display file's 6912 bytes and the border's colour for each raster line go
//! up as two small integer textures, and one full-screen pass (`ula.wgsl`) reads every pixel of the
//! glass out of them as the chip did. Its pipeline is made off the frame (`Later`).

use crate::screen::{H, SIZE, W};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// The most raster lines the border keeps (a 64×64 texture).
pub const LINES: usize = 4096;

pub struct Ula {
    disp: wgpu::Texture,
    border: wgpu::Texture,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    pipeline: Later<wgpu::RenderPipeline>,
}

fn tex(gpu: &Gpu, label: &str, w: u32, h: u32) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Uint,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    }
}

fn uint_texture() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Uint,
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn write(gpu: &Gpu, t: &wgpu::Texture, bytes: &[u8], w: u32, h: u32) {
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: t,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(w),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
}

/// Where the picture sits on the glass: its top left (pixels) and its pixels a Spectrum pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub origin: [f32; 2],
    pub scale: f32,
}

impl Place {
    /// The picture as tall as the glass, its sides cropped by up to a twentieth each on a phone a little
    /// taller than it (as a television's overscan cut the picture's edges); on a squarer glass as tall
    /// as it with the border either side, on a taller one as wide as the crop allows with the border
    /// above and below. A whole number of pixels a pixel when that loses no more than a tenth.
    pub fn of(w: f32, h: f32) -> Place {
        let fit = (w / W as f32 * 1.1).min(h / H as f32);
        let scale = if fit >= 1.0 && fit.floor() >= fit * 0.9 {
            fit.floor()
        } else {
            fit.max(0.05)
        };
        Place {
            origin: [
                ((w - W as f32 * scale) * 0.5).round(),
                ((h - H as f32 * scale) * 0.5).round(),
            ],
            scale,
        }
    }

    /// A point on the glass (pixels) in the Spectrum's pixels.
    pub fn to_screen(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (p[0] - self.origin[0]) / self.scale,
            (p[1] - self.origin[1]) / self.scale,
        ]
    }

    pub fn to_glass(&self, s: [f32; 2]) -> [f32; 2] {
        [
            self.origin[0] + s[0] * self.scale,
            self.origin[1] + s[1] * self.scale,
        ]
    }

    /// The raster line (in the border's count from the glass's top) of the picture's line 0.
    pub fn first_line(&self) -> f32 {
        (self.origin[1] / self.scale.max(1.0)).floor()
    }
}

impl Ula {
    pub fn new(gpu: &Gpu) -> Ula {
        let disp = tex(gpu, "dallol display file", 32, (SIZE / 32) as u32);
        let border = tex(gpu, "dallol border", 64, 64);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("dallol ula"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("dallol ula"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                    entry(1, uint_texture()),
                    entry(2, uint_texture()),
                ],
            });
        let (dv, bv) = (
            disp.create_view(&Default::default()),
            border.create_view(&Default::default()),
        );
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("dallol ula"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&dv),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&bv),
                },
            ],
        });
        let pipeline = {
            let gpu = gpu.clone();
            Later::new(move || {
                let shader = gpu.shader("dallol ula", include_str!("ula.wgsl"));
                gpu.fullscreen_pipeline("dallol ula", &shader, &[&bgl], None)
            })
        };
        Ula {
            disp,
            border,
            uniform,
            bind,
            pipeline,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    pub fn load(&self, gpu: &Gpu, display: &[u8]) {
        write(gpu, &self.disp, display, 32, (SIZE / 32) as u32);
    }

    /// The border's colour for each raster line from the glass's top (`LINES` of them).
    pub fn load_border(&self, gpu: &Gpu, lines: &[u8]) {
        write(gpu, &self.border, lines, 64, 64);
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        at: Place,
        flash: bool,
        lines: usize,
    ) {
        let u: [f32; 8] = [
            size[0] as f32,
            size[1] as f32,
            at.origin[0],
            at.origin[1],
            at.scale,
            flash as u8 as f32,
            lines.clamp(1, LINES) as f32,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        let mut enc = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("dallol ula"),
            });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("dallol ula"),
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
