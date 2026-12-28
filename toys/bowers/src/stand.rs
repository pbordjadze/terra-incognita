//! The aerial-image stand's one picture: the cels and the plate side by side in one texture, so the camera
//! (`camera.wgsl`) photographs both onto one negative at once, as the stand's camera did: the plate seen
//! projected (weave, softness, the field lens's hot spot), the cels sharp on the lens, and then both through
//! the same negative and print (its grain, its colour) and the same iris. The cels fill the top, the screen's
//! size; the plate, made once at half the screen's pixels, is copied in below them after each drawing.

use toy_kit::Gpu;

pub struct Stand {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    /// the screen's size: the cels' part, at the top
    pub cels: [u32; 2],
    /// the plate's own texture, and its size
    pub plate: wgpu::Texture,
    pub plate_view: wgpu::TextureView,
    pub plate_size: [u32; 2],
}

impl Stand {
    pub fn plate_size(size: [u32; 2]) -> [u32; 2] {
        [(size[0] / 2).max(1), (size[1] / 2).max(1)]
    }

    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Stand {
        let size = [size[0].max(1), size[1].max(1)];
        let ps = Self::plate_size(size);
        let make = |label: &str, s: [u32; 2], usage: wgpu::TextureUsages| {
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: s[0],
                    height: s[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: gpu.format,
                usage,
                view_formats: &[],
            })
        };
        let use_ = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let texture = make(
            "bowers stand",
            [size[0], size[1] + ps[1]],
            use_ | wgpu::TextureUsages::COPY_DST,
        );
        let plate = make("bowers plate", ps, use_ | wgpu::TextureUsages::COPY_SRC);
        Stand {
            view: texture.create_view(&Default::default()),
            texture,
            cels: size,
            plate_view: plate.create_view(&Default::default()),
            plate,
            plate_size: ps,
        }
    }

    /// After the cels are painted (which clears the whole stand): the plate laid in below them.
    pub fn lay_plate(&self, enc: &mut wgpu::CommandEncoder) {
        enc.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.plate,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: self.cels[1],
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: self.plate_size[0],
                height: self.plate_size[1],
                depth_or_array_layers: 1,
            },
        );
    }
}
