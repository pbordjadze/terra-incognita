//! The stage: the tabletop set (modelled clay ground, the painted backcloth of Hustai's hills) and the
//! clay figures on it, lit by the studio's lamps, exposed into a picture once a drawing (`scene.wgsl`).
//! Its own pipeline, as the kit's backdrop is made, with room for every figure's pose in one uniform.

use crate::pose::{Figure, MAX, STRIDE};
use crate::view::View;
use toy_kit::later::Later;
use toy_kit::Gpu;

const HEAD: usize = 8;
const VEC4S: usize = HEAD + MAX * STRIDE;
const SCENE: &str = include_str!("scene.wgsl");

/// A shader's source: the one built in, or (for working on the look without a rebuild, off the web) the
/// file of that name in the directory `HUSTAI_WGSL` names.
pub fn source(name: &str, built_in: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(dir) = std::env::var("HUSTAI_WGSL") {
        if let Ok(s) = std::fs::read_to_string(std::path::Path::new(&dir).join(name)) {
            return s;
        }
    }
    let _ = name;
    built_in.to_string()
}

/// What the stage is told besides the figures.
#[derive(Clone, Copy, Debug, Default)]
pub struct Light {
    /// the drawing's number (for the clay's re-handled surface) and Reduce Motion
    pub drawing: f32,
    pub still: f32,
    /// how far into dusk (0 late afternoon .. 1 the sun gone)
    pub dusk: f32,
    /// the ring's centre and how alarmed the herd is; where the lens is focused (m)
    pub c: [f32; 2],
    pub alarm: f32,
    pub focus: f32,
    pub time: f32,
}

pub struct Stage {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    data: Vec<[f32; 4]>,
}

impl Stage {
    pub fn new(gpu: &Gpu) -> Stage {
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hustai stage"),
            size: (VEC4S * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("hustai stage"),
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
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hustai stage"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = {
            let gpu = gpu.clone();
            Later::new(move || {
                let shader = gpu.shader("hustai stage", &source("scene.wgsl", SCENE));
                gpu.fullscreen_pipeline("hustai stage", &shader, &[&bgl], None)
            })
        };
        Stage {
            pipeline,
            bind,
            uniform,
            data: vec![[0.0; 4]; VEC4S],
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Exposes one picture of the set into `target` (its size in pixels).
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        view: &View,
        light: &Light,
        figures: &[Figure],
    ) {
        let n = figures.len().min(MAX);
        let f = |v: [f64; 3], w: f64| [v[0] as f32, v[1] as f32, v[2] as f32, w as f32];
        self.data[0] = [size[0] as f32, size[1] as f32, light.drawing, light.still];
        self.data[1] = f(view.eye, view.tanv);
        self.data[2] = f(view.fwd, view.aspect);
        self.data[3] = f(view.right, n as f64);
        self.data[4] = f(view.up, light.time as f64);
        self.data[5] = [light.dusk, 0.0, 0.0, 0.0];
        self.data[6] = [light.c[0], light.c[1], light.alarm, light.focus];
        self.data[7] = [0.0; 4];
        for (k, fig) in figures.iter().take(n).enumerate() {
            for (j, v) in fig.v.iter().enumerate() {
                self.data[HEAD + k * STRIDE + j] = *v;
            }
        }
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&self.data));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hustai stage"),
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
            pass.set_pipeline(self.pipeline.wait());
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
