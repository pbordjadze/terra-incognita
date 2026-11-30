//! The lanterns on the GPU: the painted atlas (with its mip levels, the lenses' focus), the smoke's
//! grid, and one full-screen pass (`project.wgsl`) that sums every lantern's light on the screen.

use crate::glass::{Atlas, Region};
use crate::mist::{GH, GW};
use crate::slides::*;
use toy_kit::Gpu;

/// The uniforms, ten vec4s (project.wgsl's `U`).
pub type Uniform = [[f32; 4]; 10];

pub struct Lanterns {
    atlas: wgpu::Texture,
    smoke: wgpu::Texture,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    pipeline: wgpu::RenderPipeline,
    smoke_bytes: Vec<u16>,
}

pub const MIPS: u32 = 6;

fn region(r: Region) -> String {
    let [u, v, w, h] = r.uv(ATLAS);
    format!("vec4<f32>({u:.6}, {v:.6}, {w:.6}, {h:.6})")
}

/// The shader with the atlas's regions and the slides' geometry written in.
pub fn wgsl() -> String {
    let consts = format!(
        "const ATLAS_W: f32 = {aw:.1};\nconst ATLAS_H: f32 = {ah:.1};\n\
         const R_SKY: vec4<f32> = {sky};\nconst R_ROCK: vec4<f32> = {rock};\nconst R_BODY: vec4<f32> = {body};\n\
         const R_ARM: vec4<f32> = {arm};\nconst R_LEG: vec4<f32> = {leg};\nconst R_FIELD: vec4<f32> = {field};\n\
         const R_GLORY: vec4<f32> = {glory};\nconst R_MAT: vec4<f32> = {mat};\n\
         const SKY_AZ: f32 = {saz:.3};\nconst SKY_EL: f32 = {sel:.3};\nconst ROCK_M: f32 = {rm:.3};\n\
         const SHOULDER_X: f32 = {shx:.4};\nconst SHOULDER_Y: f32 = {shy:.4};\nconst HIP_X: f32 = {hx:.4};\nconst HIP_Y: f32 = {hy:.4};\n\
         const ARM_Y0: f32 = {a0:.3};\nconst ARM_Y1: f32 = {a1:.3};\nconst LEG_Y0: f32 = {l0:.3};\nconst LEG_Y1: f32 = {l1:.3};\n\
         const EYE_Y: f32 = {eye:.3};\nconst DEPTH_OVER_VIS: f32 = {dv:.4};\nconst GLORY_DEG: f32 = {gd:.3};\n",
        aw = ATLAS[0] as f32,
        ah = ATLAS[1] as f32,
        sky = region(SKY),
        rock = region(ROCK),
        body = region(BODY),
        arm = region(ARM),
        leg = region(LEG),
        field = region(FIELD),
        glory = region(GLORYR),
        mat = region(MAT),
        saz = SKY_AZ,
        sel = SKY_EL,
        rm = ROCK_M,
        shx = SHOULDER[0],
        shy = SHOULDER[1],
        hx = HIP[0],
        hy = HIP[1],
        a0 = ARM_Y[0],
        a1 = ARM_Y[1],
        l0 = LEG_Y[0],
        l1 = LEG_Y[1],
        eye = EYE_Y,
        dv = crate::stage::CLOUD_DEPTH_M / crate::stage::VISIBILITY_M,
        gd = crate::glory_table::ANGLE_MAX,
    );
    format!("{consts}{}", include_str!("project.wgsl"))
}

/// The eye's height on the walker (walker heights): the antisolar point is its shadow.
pub const EYE_Y: f32 = 0.89;

impl Lanterns {
    pub fn new(gpu: &Gpu) -> Lanterns {
        let (atlas, smoke) = textures(gpu);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("brocken-u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let samp = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("brocken-samp"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let bgl = layout(gpu);
        let av = atlas.create_view(&Default::default());
        let sv = smoke.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("brocken"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&av),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&samp),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&sv),
                },
            ],
        });
        let shader = gpu.shader("brocken-project", &wgsl());
        let pipeline = gpu.fullscreen_pipeline("brocken-project", &shader, &[&bgl], None);
        Lanterns {
            atlas,
            smoke,
            uniform,
            bind,
            pipeline,
            smoke_bytes: Vec::new(),
        }
    }

    /// The painted slides, every mip level (once, when the painting is done).
    pub fn upload_atlas(&self, gpu: &Gpu, a: &Atlas) {
        for (level, (w, h, bytes)) in a.levels(MIPS).into_iter().enumerate() {
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.atlas,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w as u32 * 4),
                    rows_per_image: Some(h as u32),
                },
                wgpu::Extent3d {
                    width: w as u32,
                    height: h as u32,
                    depth_or_array_layers: 1,
                },
            );
        }
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        u: &Uniform,
        mist: &crate::mist::Mist,
    ) {
        mist.texels(&mut self.smoke_bytes);
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.smoke,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(&self.smoke_bytes),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(GW as u32 * 2),
                rows_per_image: Some(GH as u32),
            },
            wgpu::Extent3d {
                width: GW as u32,
                height: GH as u32,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("brocken"),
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
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// The atlas (mipmapped, sRGB) and the smoke's grid (one half float a cell).
fn textures(gpu: &Gpu) -> (wgpu::Texture, wgpu::Texture) {
    let atlas = gpu.texture(&wgpu::TextureDescriptor {
        label: Some("brocken-atlas"),
        size: wgpu::Extent3d {
            width: ATLAS[0] as u32,
            height: ATLAS[1] as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: MIPS,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let smoke = gpu.texture(&wgpu::TextureDescriptor {
        label: Some("brocken-smoke"),
        size: wgpu::Extent3d {
            width: GW as u32,
            height: GH as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    (atlas, smoke)
}

/// The pass's bindings: the uniforms, the atlas, a sampler, the smoke.
fn layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    let tex = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("brocken"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                tex(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                tex(3),
            ],
        })
}
