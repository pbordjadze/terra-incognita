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
    let ms = wgpu::MultisampleState {
        count: MSAA,
        mask: !0,
        alpha_to_coverage_enabled: false,
    };
    let sky_pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("sky"),
        bind_group_layouts: &[Some(&sky_layout)],
        immediate_size: 0,
    });
    let sky_pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sky"),
        layout: Some(&sky_pl),
        vertex: wgpu::VertexState {
            module: &sky_shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: ms,
        fragment: Some(wgpu::FragmentState {
            module: &sky_shader,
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
    let reed_pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("reeds"),
        layout: Some(&sky_pl),
        vertex: wgpu::VertexState {
            module: &sky_shader,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: ms,
        fragment: Some(wgpu::FragmentState {
            module: &sky_shader,
            entry_point: Some("fs_reeds"),
            targets: &[Some(wgpu::ColorTargetState {
                format: gpu.format,
                blend: Some(toy_kit::Gpu::over()),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    });
    let bird_pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("birds"),
        bind_group_layouts: &[Some(&bird_layout)],
        immediate_size: 0,
    });
    let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
    let bird_pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("birds"),
        layout: Some(&bird_pl),
        vertex: wgpu::VertexState {
            module: &bird_shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Inst>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &attrs,
            })],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState {
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: None,
        multisample: ms,
        fragment: Some(wgpu::FragmentState {
            module: &bird_shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: gpu.format,
                blend: Some(toy_kit::Gpu::over()),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    });
    Pipes {
        sky: sky_pipe,
        reeds: reed_pipe,
        birds: bird_pipe,
    }
}
