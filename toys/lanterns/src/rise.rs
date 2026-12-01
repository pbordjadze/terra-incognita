//! A plate sent up to the GPU a slice at a time: the kit's `Texture::from_pixels` writes every mip and waits
//! for the GPU in one go, which for the lanterns' 1280 × 2112 plate was one warming slice past the budget.
//! Here each slice writes a band of one level's rows, and the next level is halved (the kit's box filter),
//! a big level's in a slice of its own.

use toy_kit::gpu::textures::{settle, Pixels};
use toy_kit::gpu::{Gpu, Texture};

/// Pixels a slice writes.
const PER_SLICE: u32 = 400_000;

pub struct Rise {
    texture: wgpu::Texture,
    size: [u32; 2],
    mips: u32,
    mip: u32,
    level: Pixels,
    row: u32,
    /// the level is written; the next slice halves it
    halve: bool,
}

impl Rise {
    pub fn new(gpu: &Gpu, label: &str, p: Pixels, srgb: bool) -> Rise {
        let format = match (p.channels, srgb) {
            (1, _) => wgpu::TextureFormat::R8Unorm,
            (_, true) => wgpu::TextureFormat::Rgba8UnormSrgb,
            _ => wgpu::TextureFormat::Rgba8Unorm,
        };
        let mips = 32 - p.width.max(p.height).leading_zeros();
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Rise {
            texture,
            size: [p.width, p.height],
            mips,
            mip: 0,
            level: p,
            row: 0,
            halve: false,
        }
    }

    /// One slice (about `PER_SLICE` pixels written or halved); the texture once every level is up.
    pub fn step(&mut self, gpu: &Gpu) -> Option<Texture> {
        let mut budget = PER_SLICE;
        while budget > 0 {
            if self.halve {
                self.level = half(&self.level);
                self.mip += 1;
                self.row = 0;
                self.halve = false;
                budget = budget.saturating_sub(self.level.width * self.level.height * 4);
                continue;
            }
            budget = budget.saturating_sub(self.write_band(gpu, budget));
            if self.row < self.level.height {
                continue;
            }
            if self.mip + 1 == self.mips {
                settle(gpu);
                let view = self.texture.create_view(&Default::default());
                let [width, height] = self.size;
                return Some(Texture {
                    texture: self.texture.clone(),
                    view,
                    width,
                    height,
                });
            }
            // halving a big level (all of it at once) starts a slice of its own
            self.halve = true;
            if self.level.width * self.level.height > PER_SLICE {
                break;
            }
        }
        gpu.queue.submit([]);
        None
    }

    /// Writes up to `budget` pixels of the level's next rows; the pixels written.
    fn write_band(&mut self, gpu: &Gpu, budget: u32) -> u32 {
        let l = &self.level;
        let band = (budget / l.width).max(1).min(l.height - self.row);
        let row_bytes = (l.width * l.channels) as usize;
        let from = self.row as usize * row_bytes;
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: self.mip,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: self.row,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            &l.data[from..from + band as usize * row_bytes],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes as u32),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: l.width,
                height: band,
                depth_or_array_layers: 1,
            },
        );
        self.row += band;
        band * l.width
    }
}

/// The next mip: each texel the mean of four (the kit's filter, so the plate looks as it did).
fn half(p: &Pixels) -> Pixels {
    let (w, h, c) = (
        (p.width / 2).max(1),
        (p.height / 2).max(1),
        p.channels as usize,
    );
    let (pw, ph) = (p.width as usize, p.height as usize);
    let mut data = vec![0u8; (w * h) as usize * c];
    for y in 0..h as usize {
        let (y0, y1) = ((2 * y).min(ph - 1), (2 * y + 1).min(ph - 1));
        for x in 0..w as usize {
            let (x0, x1) = ((2 * x).min(pw - 1), (2 * x + 1).min(pw - 1));
            for k in 0..c {
                let at = |sx: usize, sy: usize| p.data[(sy * pw + sx) * c + k] as u32;
                let s = at(x0, y0) + at(x1, y0) + at(x0, y1) + at(x1, y1);
                data[(y * w as usize + x) * c + k] = ((s + 2) / 4) as u8;
            }
        }
    }
    Pixels {
        width: w,
        height: h,
        channels: c as u32,
        data,
    }
}
