//! Frost's pipelines, compiled on a thread of their own from `new` (`toy_kit::later::Later`): on
//! lavapipe they were most of its opening. `warm` says not done until they are, and a frame before
//! then waits for them.

use toy_kit::Gpu;

use crate::steps;

pub struct Pipes {
    pub steps: steps::Pipes,
    pub seed: wgpu::ComputePipeline,
    pub melt_cells: wgpu::ComputePipeline,
    pub melt_pane: wgpu::ComputePipeline,
    pub probe: wgpu::ComputePipeline,
    pub clear: wgpu::ComputePipeline,
    pub relax: wgpu::ComputePipeline,
    pub paint: wgpu::ComputePipeline,
    pub draw: wgpu::RenderPipeline,
}

/// The automaton's pipelines over the `sim` layout (and the steps' `layouts`), and the window's over
/// `draw_layout`.
pub fn make(
    gpu: &Gpu,
    sim: &wgpu::BindGroupLayout,
    layouts: &[wgpu::BindGroupLayout; 2],
    draw_layout: &wgpu::BindGroupLayout,
) -> Pipes {
    let dev = &gpu.device;
    let shader = gpu.shader("frost sim", include_str!("frost.wgsl"));
    let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("frost sim"),
        bind_group_layouts: &[Some(sim)],
        immediate_size: 0,
    });
    let compute = |entry: &str| {
        dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(entry),
            layout: Some(&pl),
            module: &shader,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        })
    };
    let draw_shader = gpu.shader("frost pane", include_str!("pane.wgsl"));
    Pipes {
        steps: steps::Pipes::new(dev, sim, layouts, &shader),
        seed: compute("seed"),
        melt_cells: compute("melt_cells"),
        melt_pane: compute("melt_pane"),
        paint: compute("paint"),
        probe: compute("probe"),
        clear: compute("clear"),
        relax: compute("relax"),
        draw: gpu.fullscreen_pipeline("frost pane", &draw_shader, &[draw_layout], None),
    }
}
