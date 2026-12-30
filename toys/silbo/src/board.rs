//! The background's board painted a strip at a time. The land (`land.wgsl`) is the heaviest thing drawn,
//! and it is painted again each time the light moves on a little; painted whole, that one frame took far
//! longer than the rest (about one in a hundred). Here the next board is painted a strip a frame into a
//! second layer and laid in when it is whole, so no frame carries it all. The kit's `Backdrop` paints only
//! a whole target, cleared, so this is its pass with a scissor, kept in the crate.

use toy_kit::backdrop::{BackdropParams, PRELUDE};
use toy_kit::later::Later;
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// Strips a board is painted in, and how many fall due a second: on a phone a strip every other frame or
/// so. Drawn seldom (a check drawing only the frames it looks at), a board is painted whole when begun,
/// so the board shown at a moment is the same however often it is drawn.
pub const STRIPS: u32 = 6;
const STRIPS_A_SECOND: f64 = 30.0;

pub struct Board {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    /// the board shown, and the one being painted behind it
    pub front: Layer,
    back: Layer,
    /// the hour shown, and the hour being painted and its next strip
    pub painted: Option<f32>,
    painting: Option<(f32, u32)>,
    /// when the board being painted was begun, and when it was last drawn
    begun: f64,
    drawn_at: f64,
}

impl Board {
    pub fn new(gpu: &Gpu, size: [u32; 2], body: &str) -> Board {
        let src = format!("{body}\n{PRELUDE}");
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("silbo land"),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("silbo land"),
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
            label: Some("silbo land"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = {
            let gpu = gpu.clone();
            Later::new(move || {
                let shader = gpu.shader("silbo land", &src);
                gpu.fullscreen_pipeline("silbo land", &shader, &[&bgl], None)
            })
        };
        Board {
            pipeline,
            bind,
            uniform,
            front: Layer::new(gpu, size),
            back: Layer::new(gpu, size),
            painted: None,
            painting: None,
            begun: 0.0,
            drawn_at: f64::NEG_INFINITY,
        }
    }

    /// Whether its pipeline is made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Paint on toward the board at `hour` (`params` with it) at time `t`: the whole of it at once when none
    /// is shown yet, else the strips due by now. True when a new board was laid in.
    pub fn paint(&mut self, gpu: &Gpu, hour: f32, params: &BackdropParams, t: f64) -> bool {
        if self.painted.is_none() {
            self.painting = Some((hour, 0));
            while self.painting.is_some() {
                self.strip(gpu, params);
            }
            self.drawn_at = t;
            return true;
        }
        if self.painting.is_none() && self.painted.is_some_and(|h| (h - hour).abs() > 0.006) {
            self.painting = Some((hour, 0));
            self.begun = t;
        }
        let seldom = t - self.drawn_at > 0.1;
        self.drawn_at = t;
        let due = if seldom {
            STRIPS
        } else {
            (((t - self.begun).max(0.0) * STRIPS_A_SECOND) as u32).saturating_add(1)
        };
        // (every strip of one board at the hour it was begun at)
        while let Some((_, k)) = self.painting {
            if k >= due {
                return false;
            }
            self.strip(gpu, params);
        }
        true
    }

    fn strip(&mut self, gpu: &Gpu, p: &BackdropParams) {
        let Some((hour, k)) = self.painting else {
            return;
        };
        let size = self.back.size;
        let data: [f32; 20] = [
            size[0] as f32,
            size[1] as f32,
            p.time,
            p.scale,
            p.center[0],
            p.center[1],
            0.0,
            0.0,
            hour,
            p.p[1],
            p.p[2],
            p.p[3],
            p.p[4],
            p.p[5],
            p.p[6],
            p.p[7],
            0.0,
            0.0,
            0.0,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let y0 = size[1] * k / STRIPS;
        let y1 = size[1] * (k + 1) / STRIPS;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("silbo land strip"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.back.view,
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
            if y1 > y0 {
                pass.set_pipeline(self.pipeline.wait());
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_scissor_rect(0, y0, size[0], y1 - y0);
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
        if k + 1 >= STRIPS {
            std::mem::swap(&mut self.front, &mut self.back);
            self.painted = Some(hour);
            self.painting = None;
        } else {
            self.painting = Some((hour, k + 1));
        }
    }
}
