//! Meander in sand on a lightbox, as Caroline Leaf made *Sand, or Peter and the Wolf* at Harvard in 1969:
//! "a small square box with a one-inch layer of sand is lit from below and filmed from above … by
//! varying the thickness of the sand, all shades of grey are possible"; marks made "with either her
//! hands or a small tool", two frames photographed, the sand changed slightly, two more (SOURCES.md).
//!
//! The sand itself is `glass` (grains in every cell, only ever moved, by the hand toward the storyboard
//! and by a finger); this is the lamp and the camera: the light through each grain, the lamp hot in the
//! middle of the box, black-and-white film. A drawing twelve times a second, each shown for two of the
//! film's frames; the camera never moves ("in my films the camera is completely static").

/// The style, credited at the foot of the sheet (`Toy::style`).
pub const STYLE: toy_kit::info::Style = toy_kit::info::Style {
    name: "Sand, or Peter and the Wolf",
    maker: "Caroline Leaf",
    place: "Harvard, Cambridge, Massachusetts",
    year: 1969,
};

/// Cells of sand across the screen's short side.
pub const CELLS: f64 = 210.0;
/// Drawings a second (each photographed twice at 24 frames a second).
pub const FRAMES_HZ: f64 = 12.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct U {
    size: [f32; 2],
    grid: [f32; 2],
    cell: f32,
    drawing: f32,
    px: f32,
    pad: f32,
}

/// The lamp, the glass's grains as a texture (a byte a cell) and the camera's pipeline.
pub struct Lightbox {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ubuf: wgpu::Buffer,
    grains: Option<(wgpu::Texture, [u32; 2], wgpu::BindGroup)>,
    bytes: Vec<u8>,
}

impl Lightbox {
    pub fn new(gpu: &toy_kit::Gpu) -> Lightbox {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("sand"),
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
        let shader = gpu.shader("sand", include_str!("sand.wgsl"));
        let pipeline = gpu.fullscreen_pipeline("sand", &shader, &[&layout], None);
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("sand"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Lightbox {
            pipeline,
            layout,
            sampler,
            ubuf,
            grains: None,
            bytes: Vec::new(),
        }
    }

    /// The glass as it lies now, sent to the GPU (a byte a cell, as many grains as it holds).
    pub fn send(&mut self, gpu: &toy_kit::Gpu, glass: &crate::glass::Glass) {
        let size = [glass.w as u32, glass.h as u32];
        if self.grains.as_ref().is_none_or(|g| g.1 != size) {
            let tex = gpu.texture(&wgpu::TextureDescriptor {
                label: Some("grains"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sand"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.ubuf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            self.grains = Some((tex, size, bind));
        }
        // (rows padded to 256 bytes, as a texture copy wants them)
        let row = (glass.w as u32).div_ceil(256) * 256;
        self.bytes.clear();
        self.bytes.resize((row as usize) * glass.h, 0);
        for y in 0..glass.h {
            let src = &glass.grains[y * glass.w..(y + 1) * glass.w];
            let dst = &mut self.bytes[y * row as usize..y * row as usize + glass.w];
            for (d, &g) in dst.iter_mut().zip(src) {
                *d = g.min(255) as u8;
            }
        }
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.grains.as_ref().unwrap().0,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(glass.h as u32),
            },
            wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
        );
    }

    /// The camera's frame: the lamp through the sand. `cell` pixels a cell; `drawing` the drawing's
    /// number (the film's grain is new each one; still with Reduce Motion).
    pub fn film(
        &self,
        gpu: &toy_kit::Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        size: [u32; 2],
        cell: f32,
        drawing: f32,
    ) {
        let Some((_, grid, bind)) = &self.grains else {
            return;
        };
        let u = U {
            size: [size[0] as f32, size[1] as f32],
            grid: [grid[0] as f32, grid[1] as f32],
            cell,
            drawing,
            px: size[0].min(size[1]) as f32 / 1179.0,
            pad: 0.0,
        };
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sand"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: out,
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
        rp.set_pipeline(&self.pipeline);
        rp.set_bind_group(0, bind, &[]);
        rp.draw(0..3, 0..1);
    }
}
