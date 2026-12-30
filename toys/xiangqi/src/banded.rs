//! The hide sheet made into a mipped texture in pieces small enough for `warm`'s slices. The kit's
//! `textures::Loading` writes a whole level a piece, and this sheet's first level (2048 x 2464, 20 MB) and its
//! first halving each held a warming slice for 20 to 40 ms on a busy machine; here every piece is a band of
//! rows, about half a megabyte of work, uploaded or halved. The texture is the same as `Loading` makes: each mip
//! the mean of four texels of the last (a side of one texel repeating its edge). The decoding is the kit's,
//! on a thread of its own where there are threads (`Later`).

use toy_kit::gpu::textures::{decode, Pixels};
use toy_kit::gpu::Texture;
use toy_kit::later::Later;
use toy_kit::Gpu;

/// About how many bytes of work a piece does.
const PIECE: usize = 1 << 19;

enum Stage {
    Decoding(Later<anyhow::Result<Pixels>>),
    Levels {
        texture: wgpu::Texture,
        mips: u32,
        /// the level being written, how many of its rows are written, and the next level being made from it
        level: Pixels,
        m: u32,
        written: u32,
        next: Option<(Pixels, u32)>,
    },
    Done(Texture),
    Gone,
}

pub struct Banded {
    label: &'static str,
    width: u32,
    height: u32,
    stage: Stage,
}

impl Banded {
    /// `bytes` a PNG, made into RGBA8 (unorm, not sRGB).
    pub fn new(label: &'static str, bytes: Vec<u8>) -> Banded {
        Banded {
            label,
            width: 0,
            height: 0,
            stage: Stage::Decoding(Later::new(move || decode(&bytes, 4))),
        }
    }

    pub fn texture(&self) -> Option<&Texture> {
        match &self.stage {
            Stage::Done(t) => Some(t),
            _ => None,
        }
    }

    /// One piece of the work; true once the texture is made. A sheet that will not decode is an error, once.
    pub fn step(&mut self, gpu: &Gpu) -> anyhow::Result<bool> {
        self.stage = match std::mem::replace(&mut self.stage, Stage::Gone) {
            Stage::Decoding(mut d) => {
                if !d.ready() {
                    self.stage = Stage::Decoding(d);
                    return Ok(false);
                }
                let p = d.take().expect("decoded")?;
                self.start(gpu, p)
            }
            Stage::Levels {
                texture,
                mips,
                level,
                m,
                written,
                next,
            } => self.piece(gpu, texture, mips, level, m, written, next),
            s => s,
        };
        Ok(matches!(self.stage, Stage::Done(_)))
    }

    fn start(&mut self, gpu: &Gpu, p: Pixels) -> Stage {
        self.width = p.width;
        self.height = p.height;
        let mips = 32 - p.width.max(p.height).leading_zeros();
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some(self.label),
            size: wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        Stage::Levels {
            texture,
            mips,
            level: p,
            m: 0,
            written: 0,
            next: None,
        }
    }

    #[allow(clippy::too_many_arguments)] // the fields of `Stage::Levels`, moved through one piece
    fn piece(
        &mut self,
        gpu: &Gpu,
        texture: wgpu::Texture,
        mips: u32,
        level: Pixels,
        m: u32,
        written: u32,
        next: Option<(Pixels, u32)>,
    ) -> Stage {
        let row = (level.width * 4) as usize;
        if written < level.height {
            // a band of this level's rows to the GPU
            let rows = ((PIECE / row).max(1) as u32).min(level.height - written);
            upload_rows(gpu, &texture, m, &level, written, rows);
            gpu.queue.submit([]);
            return Stage::Levels {
                texture,
                mips,
                level,
                m,
                written: written + rows,
                next,
            };
        }
        if m + 1 >= mips {
            let view = texture.create_view(&Default::default());
            return Stage::Done(Texture {
                texture,
                view,
                width: self.width,
                height: self.height,
            });
        }
        // a band of the next level's rows, each from two of this one's
        let (mut out, made) = next.unwrap_or_else(|| {
            let (w, h) = ((level.width / 2).max(1), (level.height / 2).max(1));
            let data = vec![0u8; (w * h * 4) as usize];
            (
                Pixels {
                    width: w,
                    height: h,
                    channels: 4,
                    data,
                },
                0,
            )
        });
        let rows = ((PIECE / (2 * row)).max(1) as u32).min(out.height - made);
        halve_rows(&level, &mut out, made, rows);
        if made + rows < out.height {
            Stage::Levels {
                texture,
                mips,
                level,
                m,
                written,
                next: Some((out, made + rows)),
            }
        } else {
            Stage::Levels {
                texture,
                mips,
                level: out,
                m: m + 1,
                written: 0,
                next: None,
            }
        }
    }
}

fn upload_rows(gpu: &Gpu, texture: &wgpu::Texture, m: u32, p: &Pixels, y: u32, rows: u32) {
    let row = (p.width * 4) as usize;
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: m,
            origin: wgpu::Origin3d { x: 0, y, z: 0 },
            aspect: wgpu::TextureAspect::All,
        },
        &p.data[y as usize * row..(y + rows) as usize * row],
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(p.width * 4),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: p.width,
            height: rows,
            depth_or_array_layers: 1,
        },
    );
}

/// Rows `from..from + rows` of `out`, the half of `p`: each texel the mean of four.
pub fn halve_rows(p: &Pixels, out: &mut Pixels, from: u32, rows: u32) {
    let (sw, sh) = (p.width as usize, p.height as usize);
    let w = out.width as usize;
    for y in from as usize..(from + rows) as usize {
        let r0 = &p.data[(2 * y).min(sh - 1) * sw * 4..][..sw * 4];
        let r1 = &p.data[(2 * y + 1).min(sh - 1) * sw * 4..][..sw * 4];
        let o = &mut out.data[y * w * 4..][..w * 4];
        for x in 0..w {
            let (a, b) = ((2 * x).min(sw - 1) * 4, (2 * x + 1).min(sw - 1) * 4);
            for k in 0..4 {
                let s = r0[a + k] as u32 + r0[b + k] as u32 + r1[a + k] as u32 + r1[b + k] as u32;
                o[x * 4 + k] = ((s + 2) / 4) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halving_in_bands_is_halving_at_once() {
        let (w, h) = (37u32, 22u32);
        let data: Vec<u8> = (0..w * h * 4).map(|i| (i * 7 % 251) as u8).collect();
        let p = Pixels {
            width: w,
            height: h,
            channels: 4,
            data,
        };
        let blank = || Pixels {
            width: w / 2,
            height: h / 2,
            channels: 4,
            data: vec![0; ((w / 2) * (h / 2) * 4) as usize],
        };
        let mut once = blank();
        halve_rows(&p, &mut once, 0, h / 2);
        let mut bands = blank();
        let mut y = 0;
        while y < h / 2 {
            let r = 3.min(h / 2 - y);
            halve_rows(&p, &mut bands, y, r);
            y += r;
        }
        assert_eq!(once.data, bands.data);
        // the mean of four, rounded to nearest as the kit's halving is
        let s: u32 = [0, 4, 4 * w as usize, 4 * w as usize + 4]
            .iter()
            .map(|&i| p.data[i] as u32)
            .sum();
        assert_eq!(once.data[0] as u32, (s + 2) / 4);
    }
}
