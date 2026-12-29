//! The still table under the birds (the sheet, the far trees, the trunks, the ground and the ribbons) drawn
//! once into a plate and laid down whole each frame, instead of every piece's fibre computed again for every
//! pixel each frame: that redraw was most of the toy's frame (27 of 40 ms on Linux's software GPU).
//! The plate is drawn again only when the table is laid again (a new size) or the lamp changes.

use toy_kit::Gpu;

const BLIT: &str = r#"
@group(0) @binding(0) var plate: texture_2d<f32>;
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn fs_main(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
  let n = vec2<i32>(textureDimensions(plate)) - 1;
  return textureLoad(plate, clamp(vec2<i32>(at.xy), vec2<i32>(0), n), 0);
}
"#;

/// The plate, and what it was drawn for.
pub struct Plate {
    pipe: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    made: Option<Made>,
}

struct Made {
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
    size: [u32; 2],
    light: f32,
}

impl Plate {
    pub fn new(gpu: &Gpu) -> Plate {
        let dev = &gpu.device;
        let shader = gpu.shader("lyrebirds plate", BLIT);
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lyrebirds plate"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lyrebirds plate"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lyrebirds plate"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        Plate {
            pipe,
            bgl,
            made: None,
        }
    }

    /// Whether the plate must be drawn again for this size and lamp (`fresh`: the table was laid again).
    pub fn stale(&self, size: [u32; 2], light: f32, fresh: bool) -> bool {
        fresh || !matches!(&self.made, Some(m) if m.size == size && m.light == light)
    }

    /// A plate of `size` to draw the still table on; `None` if none can be made (then draw it whole each frame).
    pub fn make(&mut self, gpu: &Gpu, size: [u32; 2], light: f32) -> Option<&wgpu::TextureView> {
        if size[0] == 0 || size[1] == 0 {
            self.made = None;
            return None;
        }
        if !matches!(&self.made, Some(m) if m.size == size) {
            let tex = gpu.texture(&wgpu::TextureDescriptor {
                label: Some("lyrebirds plate"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: gpu.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&Default::default());
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("lyrebirds plate"),
                layout: &self.bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                }],
            });
            self.made = Some(Made {
                view,
                bind,
                size,
                light,
            });
        }
        let m = self.made.as_mut()?;
        m.light = light;
        Some(&m.view)
    }

    /// Lay the plate down in `rp`, if there is one; whether it was.
    pub fn lay<'a>(&'a self, rp: &mut wgpu::RenderPass<'a>) -> bool {
        let Some(m) = &self.made else {
            return false;
        };
        rp.set_pipeline(&self.pipe);
        rp.set_bind_group(0, &m.bind, &[]);
        rp.draw(0..3, 0..1);
        true
    }
}
