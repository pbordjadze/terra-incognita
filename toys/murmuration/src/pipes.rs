//! The sky's, the reeds' and the birds' pipelines (sky.wgsl, birds.wgsl), made on a thread of their own
//! while the toy opens (`toy_kit::later::Later`): the driver's compiling them was most of a touch's
//! opening of the toy.

use crate::{Inst, MSAA};
use toy_kit::Gpu;

pub struct Pipes {
    pub sky: wgpu::RenderPipeline,
    pub reeds: wgpu::RenderPipeline,
    pub birds: wgpu::RenderPipeline,
}

/// The three, for the sky's bind group layout (`sky`) and the birds' (`bird_layout`).
pub fn make(
    gpu: &Gpu,
    sky_layout: &wgpu::BindGroupLayout,
    bird_layout: &wgpu::BindGroupLayout,
) -> Pipes {
    let dev = &gpu.device;
    let sky_shader = gpu.shader("sky", include_str!("sky.wgsl"));
    let bird_shader = gpu.shader("birds", include_str!("birds.wgsl"));
    let layout = |label, bgl| {
        dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        })
    };
    let (sky_pl, bird_pl) = (layout("sky", sky_layout), layout("birds", bird_layout));
    let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
    let instances = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Inst>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &attrs,
    })];
    let over = Some(Gpu::over());
    Pipes {
        sky: pipeline(gpu, "sky", &sky_pl, &sky_shader, ("fs_main", None), &[]),
        reeds: pipeline(gpu, "reeds", &sky_pl, &sky_shader, ("fs_reeds", over), &[]),
        birds: pipeline(
            gpu,
            "birds",
            &bird_pl,
            &bird_shader,
            ("fs_main", over),
            &instances,
        ),
    }
}

/// One of them: `vs_main` over `buffers`, then `fragment`'s entry point and blend, multisampled.
fn pipeline(
    gpu: &Gpu,
    label: &str,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    (fragment, blend): (&str, Option<wgpu::BlendState>),
    buffers: &[Option<wgpu::VertexBufferLayout>],
) -> wgpu::RenderPipeline {
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers,
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: MSAA,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fragment),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
