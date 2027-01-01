//! The clay on the GPU: two Rgba16Float pictures of the canvas, one shown while the next frame is written
//! into the other (whole from the painter's thread, or a band of rows at a time), then the two swapped.
//! Each is drawn by `clay.wgsl` through toy-kit's textured backdrop. (toy-kit's `Field` converts and sends
//! its whole grid in one call on the update, which on a loaded machine was the slowest step of a frame.)

use crate::canvas::{NX, NY};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::Gpu;

pub struct Surface {
    pictures: [wgpu::Texture; 2],
    looks: [Backdrop; 2],
    /// the picture shown
    front: usize,
}

fn picture(gpu: &Gpu) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("brooks-clay"),
        size: wgpu::Extent3d {
            width: NX as u32,
            height: NY as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl Surface {
    pub fn new(gpu: &Gpu) -> Surface {
        let body = format!(
            "const GRID = vec2<f32>({NX}.0, {NY}.0);\n\
             fn fld(cell: vec2<f32>) -> vec4<f32> {{ return textureSampleLevel(tex, samp, cell / GRID, 0.0); }}\n{}",
            include_str!("clay.wgsl")
        );
        let pictures = [picture(gpu), picture(gpu)];
        let looks = [0, 1].map(|k| {
            let view = pictures[k].create_view(&Default::default());
            Backdrop::textured(gpu, "brooks-clay", &body, &view)
        });
        Surface {
            pictures,
            looks,
            front: 0,
        }
    }

    /// Rows `y0..y1` of the clay, as half floats (the whole grid's, four a cell), into the picture not
    /// shown.
    pub fn write(&mut self, gpu: &Gpu, halves: &[u16], y0: usize, y1: usize) {
        let (y0, y1) = (y0.min(NY), y1.min(NY));
        if y0 >= y1 || halves.len() != NX * NY * 4 {
            return;
        }
        let band = &halves[y0 * NX * 4..y1 * NX * 4];
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.pictures[1 - self.front],
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: y0 as u32,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(band),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(NX as u32 * 8),
                rows_per_image: Some((y1 - y0) as u32),
            },
            wgpu::Extent3d {
                width: NX as u32,
                height: (y1 - y0) as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// The picture just sent is shown.
    pub fn flip(&mut self) {
        self.front = 1 - self.front;
    }

    /// Whether both pictures' pipelines are made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        let a = self.looks[0].ready();
        let b = self.looks[1].ready();
        a & b
    }

    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        p: &BackdropParams,
    ) {
        self.looks[self.front].render(gpu, enc, view, size, p);
    }
}
