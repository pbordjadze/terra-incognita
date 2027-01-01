//! The disc's picture sent to the GPU a piece at a time (the toy's warm slices): each mip level written
//! whole, and each next level boxed down from it in bands of rows, so no slice does the whole
//! 2048-square glass at once (the kit's `Texture::from_pixels` does it all in one call).

use toy_kit::gpu::textures::Texture;
use toy_kit::Gpu;

/// Output rows of the next level boxed down per slice (128 were up to 2 ms here).
const BAND: usize = 32;

pub struct Mipping {
    texture: wgpu::Texture,
    size: [u32; 2],
    /// The level being written or boxed down from, RGBA8.
    cur: Vec<u8>,
    cw: usize,
    chh: usize,
    /// The level being boxed down into, and the rows of it done.
    next: Vec<u8>,
    row: usize,
    level: u32,
    mips: u32,
    written: bool,
}

impl Mipping {
    pub fn new(gpu: &Gpu, label: &str, w: usize, h: usize, rgba: Vec<u8>) -> Mipping {
        let (w, h) = (w.max(1), h.max(1));
        let mips = 32 - (w.max(h) as u32).leading_zeros();
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w as u32,
                height: h as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Mipping {
            texture,
            size: [w as u32, h as u32],
            cur: rgba,
            cw: w,
            chh: h,
            next: Vec::new(),
            row: 0,
            level: 0,
            mips,
            written: false,
        }
    }

    /// One piece; the texture once every level is on the GPU.
    pub fn step(&mut self, gpu: &Gpu) -> Option<Texture> {
        if !self.written {
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.texture,
                    mip_level: self.level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &self.cur,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.cw as u32 * 4),
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: self.cw as u32,
                    height: self.chh as u32,
                    depth_or_array_layers: 1,
                },
            );
            gpu.queue.submit([]);
            self.written = true;
            if self.level + 1 >= self.mips {
                return Some(Texture {
                    view: self.texture.create_view(&Default::default()),
                    texture: self.texture.clone(),
                    width: self.size[0],
                    height: self.size[1],
                });
            }
            let (nw, nh) = ((self.cw / 2).max(1), (self.chh / 2).max(1));
            self.next = vec![0u8; nw * nh * 4];
            self.row = 0;
            return None;
        }
        let (nw, nh) = ((self.cw / 2).max(1), (self.chh / 2).max(1));
        let end = (self.row + BAND).min(nh);
        for y in self.row..end {
            for x in 0..nw {
                for k in 0..4 {
                    let mut s = 0u32;
                    for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                        let sx = (2 * x + dx).min(self.cw - 1);
                        let sy = (2 * y + dy).min(self.chh - 1);
                        s += u32::from(self.cur[(sy * self.cw + sx) * 4 + k]);
                    }
                    self.next[(y * nw + x) * 4 + k] = ((s + 2) / 4) as u8;
                }
            }
        }
        self.row = end;
        if self.row >= nh {
            self.cur = std::mem::take(&mut self.next);
            self.cw = nw;
            self.chh = nh;
            self.level += 1;
            self.written = false;
        }
        None
    }
}
