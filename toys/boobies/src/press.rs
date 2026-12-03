//! The press: prints a strip's thirteen drawings into the strip texture (`print.wgsl`), a few each frame so no
//! frame waits on a whole strip. The texture holds two strips one above the other: the one in the drum, and the
//! next one being printed; the drum changes over when the next is done (`ready`).

use crate::pose::{self, Dance, FRAMES};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// A drawing's height on the strip, in texels, and its width (0.8 of it).
pub const CELL_H: u32 = 300;
pub const CELL_W: u32 = 240;
/// Vec4s in one drawing's uniform (the cell, the scene, two birds).
const V4: usize = 1 + pose::SCENE_V4 + 2 * pose::BIRD_V4;
/// Drawings printed at most each frame.
pub const PER_FRAME: usize = 3;

/// What a strip shows: the dance, whether she answers, and a seed for the colourist's hand.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Strip {
    pub dance: Dance,
    pub answered: bool,
    pub shows: bool,
    pub seed: f32,
}

pub struct Press {
    pipeline: Later<wgpu::RenderPipeline>,
    binds: Vec<wgpu::BindGroup>,
    uniforms: Vec<wgpu::Buffer>,
    pub view: wgpu::TextureView,
    /// the strip half the drum shows (0 or 1), and the strip being printed into the other, with how many of
    /// its drawings are done
    pub shown: u32,
    pub showing: Option<Strip>,
    printing: Option<(Strip, usize)>,
}

impl Press {
    pub fn new(gpu: &Gpu) -> Press {
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("boobies-strip"),
            size: wgpu::Extent3d {
                width: CELL_W * FRAMES as u32,
                height: CELL_H * 2,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("boobies-press"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let mut uniforms = Vec::new();
        let mut binds = Vec::new();
        for _ in 0..FRAMES {
            let b = gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("boobies-press"),
                size: (V4 * 16) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            binds.push(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("boobies-press"),
                layout: &bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: b.as_entire_binding(),
                }],
            }));
            uniforms.push(b);
        }
        let pipeline = {
            let gpu = gpu.clone();
            Later::new(move || {
                let shader = gpu.shader("boobies-press", include_str!("print.wgsl"));
                gpu.fullscreen_pipeline("boobies-press", &shader, &[&bgl], None)
            })
        };
        Press {
            pipeline,
            binds,
            uniforms,
            view,
            shown: 0,
            showing: None,
            printing: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Starts printing `s` into the other half (a strip already printing is dropped for it).
    pub fn print(&mut self, s: Strip) {
        if self.printing.map(|p| p.0) == Some(s) {
            return;
        }
        self.printing = Some((s, 0));
    }

    /// The strip the drum will show next: being printed, or else showing.
    pub fn next(&self) -> Option<Strip> {
        self.printing.map(|p| p.0).or(self.showing)
    }

    /// Prints up to `n` drawings; true when a strip was finished and changed over.
    pub fn work(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, n: usize) -> bool {
        let Some((strip, done)) = self.printing else {
            return false;
        };
        let half = if self.showing.is_none() {
            self.shown
        } else {
            1 - self.shown
        };
        let upto = (done + n).min(FRAMES);
        for i in done..upto {
            let d = pose::drawing(strip.dance, strip.answered, strip.shows, i);
            let cell = [
                (i as u32 * CELL_W) as f32,
                (half * CELL_H) as f32,
                CELL_W as f32,
                CELL_H as f32,
            ];
            let data = pose::uniform(&d, cell, strip.seed);
            gpu.queue
                .write_buffer(&self.uniforms[i], 0, bytemuck::cast_slice(&data));
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("boobies-press"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_viewport(cell[0], cell[1], cell[2], cell[3], 0.0, 1.0);
            pass.set_scissor_rect(i as u32 * CELL_W, half * CELL_H, CELL_W, CELL_H);
            pass.set_pipeline(self.pipeline.wait());
            pass.set_bind_group(0, &self.binds[i], &[]);
            pass.draw(0..3, 0..1);
        }
        if upto < FRAMES {
            self.printing = Some((strip, upto));
            return false;
        }
        self.printing = None;
        self.shown = half;
        self.showing = Some(strip);
        true
    }
}
