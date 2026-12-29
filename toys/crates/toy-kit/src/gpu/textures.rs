//! Textures from the data: decoded as they are (no colour management, which would bend the
//! distances), with mips made here, and the noise tile the sea's shader reads.

use super::Gpu;
#[cfg(feature = "globe")]
use crate::assets::Assets;

pub struct Texture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

/// An image's pixels as RGBA8 (grey and RGB widened; a one-channel image stays one channel when
/// asked, and two channels are its red and green alone: a data sheet whose shaders read only those, held in
/// half the memory of RGBA).
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub data: Vec<u8>,
}

pub fn decode(bytes: &[u8], channels: u32) -> anyhow::Result<Pixels> {
    Ok(widen(image::load_from_memory(bytes)?, channels))
}

/// How many of the globe's pictures are decoded at once: three took the Earth's from 0.61 s to 0.30 s here (four
/// cores; two, 0.40). Each holds its picture as decoded (the largest 32 MB, RGBA at 4096 x 2048) until it is sent up,
/// so at most four are held at once, ~130 MB for a moment at launch, against ~65 one after another.
#[cfg(all(feature = "globe", not(target_arch = "wasm32")))]
const DECODERS: usize = 3;

/// Decodes each of `files` (its bytes, the channels wanted) and hands it to `each` with its index as it is done:
/// `DECODERS` at a time on their own threads where there are threads, one after another on the web. (Only the
/// globe reads them: a toy-kit without it has none to decode.)
#[cfg(feature = "globe")]
fn decode_all(
    files: Vec<(Vec<u8>, u32)>,
    mut each: impl FnMut(usize, Pixels) -> anyhow::Result<()>,
) -> anyhow::Result<()> {
    #[cfg(target_arch = "wasm32")]
    {
        for (i, (bytes, channels)) in files.into_iter().enumerate() {
            each(i, decode(&bytes, channels)?)?;
        }
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let (files, next) = (&files, &AtomicUsize::new(0));
        std::thread::scope(|s| {
            // (handed over one at a time: a decoder waits while the last is sent up)
            let (tx, rx) = std::sync::mpsc::sync_channel::<(usize, anyhow::Result<Pixels>)>(0);
            for _ in 0..DECODERS {
                let tx = tx.clone();
                s.spawn(move || loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some((bytes, channels)) = files.get(i) else {
                        break;
                    };
                    if tx.send((i, decode(bytes, *channels))).is_err() {
                        break;
                    }
                });
            }
            drop(tx);
            for (i, p) in rx {
                each(i, p?)?;
            }
            Ok(())
        })
    }
}

/// Sends what was written so far and waits for it: wgpu keeps every `write_texture`'s copy of the
/// pixels in a staging buffer until the next submission is done, so a launch that uploads the whole
/// globe would otherwise hold all of it twice at once (on a phone the GPU's memory counts toward the
/// app's limit).
pub fn settle(gpu: &Gpu) {
    gpu.queue.submit([]);
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
}

/// The next mip of an image: each texel the mean of four (the box filter the map's distances take
/// best; wrapping east-west is immaterial at a texel's scale).
fn half(p: &Pixels) -> Pixels {
    let (w, h, c) = (
        (p.width / 2).max(1) as usize,
        (p.height / 2).max(1) as usize,
        p.channels as usize,
    );
    let (sw, sh) = (p.width as usize, p.height as usize);
    let mut data = vec![0u8; w * h * c];
    for (y, out) in data.chunks_exact_mut(w * c).enumerate() {
        // (a side of one texel repeats its edge: the second row or column is the first again)
        let r0 = &p.data[(2 * y).min(sh - 1) * sw * c..][..sw * c];
        let r1 = &p.data[(2 * y + 1).min(sh - 1) * sw * c..][..sw * c];
        if sw >= 2 * w {
            for (x, o) in out.chunks_exact_mut(c).enumerate() {
                let i = 2 * x * c;
                for k in 0..c {
                    let s = r0[i + k] as u32
                        + r0[i + c + k] as u32
                        + r1[i + k] as u32
                        + r1[i + c + k] as u32;
                    o[k] = ((s + 2) / 4) as u8;
                }
            }
        } else {
            // one texel wide
            for (k, o) in out.iter_mut().enumerate() {
                let s = 2 * r0[k] as u32 + 2 * r1[k] as u32;
                *o = ((s + 2) / 4) as u8;
            }
        }
    }
    Pixels {
        width: w as u32,
        height: h as u32,
        channels: c as u32,
        data,
    }
}

/// Writes one mip level of `texture` from `level`'s pixels.
fn upload_level(gpu: &Gpu, texture: &wgpu::Texture, m: u32, level: &Pixels) {
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: m,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &level.data,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(level.width * level.channels),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: level.width,
            height: level.height,
            depth_or_array_layers: 1,
        },
    );
}

/// A picture made into a mipped texture a piece at a time (`step`), for a toy's `warm`: the decoding, the
/// widening to RGBA and each mip are separate pieces, so no one of them holds a frame for long (a
/// 2048-texel picture is some 60 ms in one go on a fast machine, more on the web). The decoding starts at
/// once on a thread of its own where there are threads (`Later`); in a browser it is a piece of its own.
/// The texture is exactly `Texture::from_pixels(&decode(bytes))`'s.
pub struct Loading {
    label: String,
    /// (widened in a slice of its own in a browser; on the decoding thread elsewhere)
    #[cfg(target_arch = "wasm32")]
    channels: u32,
    srgb: bool,
    stage: Stage,
}

/// What the decoding thread hands back: the pixels widened too where there are threads (that took some
/// 20 ms of a warming slice for a large photograph), the image alone in a browser, which widens it in a
/// slice of its own.
enum Decoded {
    #[cfg(target_arch = "wasm32")]
    Image(image::DynamicImage),
    #[cfg(not(target_arch = "wasm32"))]
    Pixels(Pixels),
}

enum Stage {
    Decoding(crate::later::Later<image::ImageResult<Decoded>>),
    #[cfg(target_arch = "wasm32")]
    Image(image::DynamicImage),
    Pixels(Pixels),
    Mips {
        texture: wgpu::Texture,
        // the level last written, and the next to make from it
        last: Pixels,
        width: u32,
        height: u32,
        next: u32,
        mips: u32,
    },
    Done(Texture),
    Gone,
}

impl Loading {
    /// `bytes` a PNG or JPEG; `channels` as `decode` takes them.
    pub fn new(label: &str, bytes: Vec<u8>, channels: u32, srgb: bool) -> Loading {
        Loading {
            label: label.to_string(),
            #[cfg(target_arch = "wasm32")]
            channels,
            srgb,
            stage: Stage::Decoding(crate::later::Later::new(move || {
                let img = image::load_from_memory(&bytes)?;
                #[cfg(not(target_arch = "wasm32"))]
                return Ok(Decoded::Pixels(widen(img, channels)));
                #[cfg(target_arch = "wasm32")]
                Ok(Decoded::Image(img))
            })),
        }
    }

    /// One piece of the work; true once the texture is made (`texture`). A picture that will not decode
    /// is an error, once.
    pub fn step(&mut self, gpu: &Gpu) -> anyhow::Result<bool> {
        self.stage = match std::mem::replace(&mut self.stage, Stage::Gone) {
            Stage::Decoding(mut d) => {
                if !d.ready() {
                    self.stage = Stage::Decoding(d);
                    return Ok(false);
                }
                match d.take().expect("decoded")? {
                    #[cfg(target_arch = "wasm32")]
                    Decoded::Image(img) => Stage::Image(img),
                    #[cfg(not(target_arch = "wasm32"))]
                    Decoded::Pixels(p) => Stage::Pixels(p),
                }
            }
            #[cfg(target_arch = "wasm32")]
            Stage::Image(img) => Stage::Pixels(widen(img, self.channels)),
            Stage::Pixels(p) => {
                let (texture, mips) = Texture::blank_mipped(gpu, &self.label, &p, self.srgb);
                upload_level(gpu, &texture, 0, &p);
                // (sent at once, so its staging copy is let go when the GPU is done with it, without
                // waiting here for that, as `settle` does)
                gpu.queue.submit([]);
                Stage::Mips {
                    texture,
                    width: p.width,
                    height: p.height,
                    last: p,
                    next: 1,
                    mips,
                }
            }
            Stage::Mips {
                texture,
                last,
                width,
                height,
                next,
                mips,
            } => {
                if next < mips {
                    let level = half(&last);
                    upload_level(gpu, &texture, next, &level);
                    gpu.queue.submit([]);
                    Stage::Mips {
                        texture,
                        last: level,
                        width,
                        height,
                        next: next + 1,
                        mips,
                    }
                } else {
                    let view = texture.create_view(&Default::default());
                    Stage::Done(Texture {
                        texture,
                        view,
                        width,
                        height,
                    })
                }
            }
            done => done,
        };
        Ok(matches!(self.stage, Stage::Done(_)))
    }

    /// The texture, once `step` has said it is made.
    pub fn texture(&self) -> Option<&Texture> {
        match &self.stage {
            Stage::Done(t) => Some(t),
            _ => None,
        }
    }
}

/// An image's pixels as `decode` gives them.
fn widen(img: image::DynamicImage, channels: u32) -> Pixels {
    let (width, height) = (img.width(), img.height());
    let data = match channels {
        1 => img.to_luma8().into_raw(),
        2 => img
            .to_rgba8()
            .into_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|t| [t[0], t[1]])
            .collect(),
        _ => img.to_rgba8().into_raw(),
    };
    Pixels {
        width,
        height,
        channels: match channels {
            1 | 2 => channels,
            _ => 4,
        },
        data,
    }
}

impl Texture {
    /// A 2D texture with a full mip chain.
    pub fn from_pixels(gpu: &Gpu, label: &str, p: &Pixels, srgb: bool) -> Texture {
        let (texture, mips) = Texture::blank_mipped(gpu, label, p, srgb);
        // mip 0 straight from the picture, each further mip from the last (no copy of the picture)
        let mut level: Option<Pixels> = None;
        for m in 0..mips {
            if m > 0 {
                level = Some(half(level.as_ref().unwrap_or(p)));
            }
            upload_level(gpu, &texture, m, level.as_ref().unwrap_or(p));
        }
        settle(gpu);
        let view = texture.create_view(&Default::default());
        Texture {
            texture,
            view,
            width: p.width,
            height: p.height,
        }
    }

    /// The texture `from_pixels` makes for `p`, its levels not yet written, and how many it has.
    fn blank_mipped(gpu: &Gpu, label: &str, p: &Pixels, srgb: bool) -> (wgpu::Texture, u32) {
        let format = match (p.channels, srgb) {
            (1, _) => wgpu::TextureFormat::R8Unorm,
            (2, _) => wgpu::TextureFormat::Rg8Unorm,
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
        (texture, mips)
    }

    /// A texture without mips (a data sheet read texel by texel).
    pub fn flat(gpu: &Gpu, label: &str, p: &Pixels) -> Texture {
        let format = match p.channels {
            1 => wgpu::TextureFormat::R8Unorm,
            2 => wgpu::TextureFormat::Rg8Unorm,
            _ => wgpu::TextureFormat::Rgba8Unorm,
        };
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &p.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(p.width * p.channels),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&Default::default());
        Texture {
            texture,
            view,
            width: p.width,
            height: p.height,
        }
    }

    /// Twelve months of one-channel sheets as the layers of one texture (sampled between months).
    pub fn months(gpu: &Gpu, label: &str, sheets: &[Pixels]) -> Texture {
        let (w, h) = (sheets[0].width, sheets[0].height);
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: sheets.len() as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (i, s) in sheets.iter().enumerate() {
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: i as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &s.data,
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
        settle(gpu);
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        Texture {
            texture,
            view,
            width: w,
            height: h,
        }
    }

    /// Terra's noise tile: gradient noise, 16 cells a side wrapping round, six samples a cell, in a
    /// 3D texture the shaders sample trilinearly (`gnoise`: a lookup an octave).
    pub fn noise_tile(gpu: &Gpu) -> Texture {
        const N: usize = 96;
        fn pcg3d(mut v: [u32; 3]) -> [u32; 3] {
            for x in v.iter_mut() {
                *x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            }
            v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
            v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
            v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
            for x in v.iter_mut() {
                *x ^= *x >> 16;
            }
            v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
            v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
            v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
            v
        }
        fn hash3(c: [i32; 3]) -> [f32; 3] {
            let h = pcg3d([c[0] as u32, c[1] as u32, c[2] as u32]);
            [
                h[0] as f32 / 4294967295.0,
                h[1] as f32 / 4294967295.0,
                h[2] as f32 / 4294967295.0,
            ]
        }
        let mut data = vec![0u8; N * N * N];
        for z in 0..N {
            for y in 0..N {
                for x in 0..N {
                    let p = [
                        (x as f32 + 0.5) / 6.0,
                        (y as f32 + 0.5) / 6.0,
                        (z as f32 + 0.5) / 6.0,
                    ];
                    let i = [p[0].floor(), p[1].floor(), p[2].floor()];
                    let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]];
                    let u: Vec<f32> = f
                        .iter()
                        .map(|&t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0))
                        .collect();
                    let mut v = 0.0f32;
                    for c in 0..8 {
                        let d = [c & 1, (c >> 1) & 1, c >> 2];
                        let cell = [
                            ((i[0] as i32 + d[0]) % 16 + 16) % 16,
                            ((i[1] as i32 + d[1]) % 16 + 16) % 16,
                            ((i[2] as i32 + d[2]) % 16 + 16) % 16,
                        ];
                        let g = hash3(cell).map(|h| h * 2.0 - 1.0);
                        let w = (if d[0] == 1 { u[0] } else { 1.0 - u[0] })
                            * (if d[1] == 1 { u[1] } else { 1.0 - u[1] })
                            * (if d[2] == 1 { u[2] } else { 1.0 - u[2] });
                        v += w
                            * (g[0] * (f[0] - d[0] as f32)
                                + g[1] * (f[1] - d[1] as f32)
                                + g[2] * (f[2] - d[2] as f32));
                    }
                    data[(z * N + y) * N + x] =
                        ((v * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                }
            }
        }
        let texture = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("noise tile"),
            size: wgpu::Extent3d {
                width: N as u32,
                height: N as u32,
                depth_or_array_layers: N as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(N as u32),
                rows_per_image: Some(N as u32),
            },
            wgpu::Extent3d {
                width: N as u32,
                height: N as u32,
                depth_or_array_layers: N as u32,
            },
        );
        let view = texture.create_view(&Default::default());
        Texture {
            texture,
            view,
            width: N as u32,
            height: N as u32,
        }
    }
}

/// Every texture the globe's passes read, and the samplers (the `globe` feature: its files are the
/// globe's NASA-derived data).
#[cfg(feature = "globe")]
pub struct Textures {
    pub geo: Texture,
    pub terrain: Texture,
    pub floor: Texture,
    /// Twelve layers: each month's sea ice.
    pub ice: Texture,
    /// The month's land (and the next's), swapped as the date moves.
    pub land_a: Texture,
    pub land_b: Texture,
    pub land_months: (u32, u32),
    /// The Earth's lights at night (one channel), for the look's night.
    pub lights: Texture,
    pub noise: Texture,
    pub linear_wrap_x: wgpu::Sampler,
    pub linear_clamp: wgpu::Sampler,
    pub nearest_clamp: wgpu::Sampler,
    pub linear_repeat: wgpu::Sampler,
}

#[cfg(feature = "globe")]
impl Textures {
    /// The globe's textures, its land on months `ma` and `mb` (0 = January: the two the date blends between).
    pub fn load(gpu: &Gpu, assets: &dyn Assets, ma: u32, mb: u32) -> anyhow::Result<Textures> {
        // (red and green only: every shader reads the coast's fine and coarse fields from geo, and the hills'
        // shade and the height from terrain; their blue (borders, rivers) and alpha go unread, so the two
        // textures take half what RGBA did, 45 MB of the Earth's 199, Dec 2026)
        let (ma, mb) = (ma % 12, mb % 12);
        // geo, terrain, the floor, twelve months of ice, the two months' land, the night: read, then decoded side
        // by side (`decode_all`) and each sent up as it comes (one after another they were ~0.6 s of Terra's 0.8
        // opening on CI's Linux, Dec 2026)
        let mut names = vec![
            ("geo.png".to_string(), 2),
            ("terrain.png".to_string(), 2),
            ("floor.png".to_string(), 1),
        ];
        names.extend((1..=12).map(|m| (format!("ice-{m:02}.png"), 1)));
        names.extend([ma, mb].map(|m| (format!("land-{:02}.jpg", m + 1), 4)));
        names.push(("night.jpg".to_string(), 1));
        let files = names
            .iter()
            .map(|(n, c)| Ok((assets.read(n)?, *c)))
            .collect::<anyhow::Result<Vec<_>>>()?;
        let mut up: Vec<Option<Texture>> = (0..names.len()).map(|_| None).collect();
        let mut ice_sheets: Vec<Option<Pixels>> = (0..12).map(|_| None).collect();
        decode_all(files, |i, p| {
            match i {
                3..=14 => ice_sheets[i - 3] = Some(p),
                _ => {
                    let label = match i {
                        0 => "geo".to_string(),
                        1 => "terrain".to_string(),
                        2 => "floor".to_string(),
                        15 => format!("land {}", ma + 1),
                        16 => format!("land {}", mb + 1),
                        _ => "lights".to_string(),
                    };
                    up[i] = Some(Texture::from_pixels(gpu, &label, &p, false));
                }
            }
            Ok(())
        })?;
        let ice_sheets: Vec<Pixels> = ice_sheets.into_iter().flatten().collect();
        let ice = Texture::months(gpu, "ice", &ice_sheets);
        let mut take = |i: usize| {
            up[i]
                .take()
                .ok_or_else(|| anyhow::anyhow!("{} wasn't decoded", names[i].0))
        };
        let (geo, terrain, floor) = (take(0)?, take(1)?, take(2)?);
        let (land_a, land_b, lights) = (take(15)?, take(16)?, take(17)?);
        let noise = Texture::noise_tile(gpu);
        let sampler = |label, u, v, filter| {
            gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some(label),
                address_mode_u: u,
                address_mode_v: v,
                address_mode_w: u,
                mag_filter: filter,
                min_filter: filter,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            })
        };
        use wgpu::AddressMode::{ClampToEdge, Repeat};
        use wgpu::FilterMode::{Linear, Nearest};
        Ok(Textures {
            geo,
            terrain,
            floor,
            ice,
            land_a,
            land_b,
            land_months: (ma, mb),
            lights,
            noise,
            linear_wrap_x: sampler("linear wrap x", Repeat, ClampToEdge, Linear),
            linear_clamp: sampler("linear clamp", ClampToEdge, ClampToEdge, Linear),
            nearest_clamp: sampler("nearest clamp", ClampToEdge, ClampToEdge, Nearest),
            linear_repeat: sampler("linear repeat", Repeat, Repeat, Linear),
        })
    }

    fn land(gpu: &Gpu, assets: &dyn Assets, m: u32) -> anyhow::Result<Texture> {
        Ok(Texture::from_pixels(
            gpu,
            &format!("land {}", m + 1),
            &decode(&assets.read(&format!("land-{:02}.jpg", m + 1))?, 4)?,
            false,
        ))
    }

    /// Keeps the two land textures on the date's months; says whether they changed (the bind groups
    /// must be remade then).
    pub fn set_months(
        &mut self,
        gpu: &Gpu,
        assets: &dyn Assets,
        ma: u32,
        mb: u32,
    ) -> anyhow::Result<bool> {
        if self.land_months == (ma, mb) {
            return Ok(false);
        }
        // (each read before anything changes: a month not there yet, on the web, leaves the two as they were,
        // to be asked again)
        let b = Self::land(gpu, assets, mb)?;
        if self.land_months.1 == ma {
            std::mem::swap(&mut self.land_a, &mut self.land_b);
        } else {
            self.land_a = Self::land(gpu, assets, ma)?;
        }
        self.land_b = b;
        self.land_months = (ma, mb);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::{half, Pixels};

    /// `half` as it was first written, texel by texel with every read clamped: the faster one must make
    /// the same bytes.
    fn half_by_texel(p: &Pixels) -> Vec<u8> {
        let (w, h, c) = (
            (p.width / 2).max(1),
            (p.height / 2).max(1),
            p.channels as usize,
        );
        let mut data = vec![0u8; (w * h) as usize * c];
        for y in 0..h as usize {
            for x in 0..w as usize {
                for k in 0..c {
                    let mut s = 0u32;
                    for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                        let sx = (2 * x + dx).min(p.width as usize - 1);
                        let sy = (2 * y + dy).min(p.height as usize - 1);
                        s += p.data[(sy * p.width as usize + sx) * c + k] as u32;
                    }
                    data[(y * w as usize + x) * c + k] = ((s + 2) / 4) as u8;
                }
            }
        }
        data
    }

    #[test]
    fn half_makes_the_same_bytes() {
        let mut seed = 0x9e37_79b9u32;
        for (width, height) in [(1, 1), (1, 7), (6, 1), (2, 2), (5, 3), (64, 33), (17, 128)] {
            for channels in [1, 2, 4] {
                let data = (0..width * height * channels)
                    .map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        (seed >> 24) as u8
                    })
                    .collect();
                let p = Pixels {
                    width,
                    height,
                    channels,
                    data,
                };
                assert_eq!(
                    half(&p).data,
                    half_by_texel(&p),
                    "{width}x{height}x{channels}"
                );
            }
        }
    }
}
