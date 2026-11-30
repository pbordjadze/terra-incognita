//! The bind group layouts of the automaton's passes and of the window's drawing.

/// The automaton's: the globals, the two grids, the mask, the stats, the field, the op, the glaze, the
/// cells a step froze (steps.rs).
pub fn sim(dev: &wgpu::Device) -> wgpu::BindGroupLayout {
    let cs = wgpu::ShaderStages::COMPUTE;
    dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("frost sim"),
        entries: &[
            uniform(0, cs),
            storage(1, true, cs),
            storage(2, false, cs),
            storage(3, false, cs),
            storage(4, false, cs),
            storage(5, false, cs),
            uniform(6, cs),
            storage(7, false, cs),
            storage(8, false, cs),
        ],
    })
}

/// A bind group of the automaton's, its buffers in binding order.
pub fn sim_bind<'a>(
    dev: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffers: impl Iterator<Item = &'a wgpu::Buffer>,
) -> wgpu::BindGroup {
    let entries: Vec<_> = (0..)
        .zip(buffers)
        .map(|(binding, b)| wgpu::BindGroupEntry {
            binding,
            resource: b.as_entire_binding(),
        })
        .collect();
    dev.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("frost sim"),
        layout,
        entries: &entries,
    })
}

/// The window's: the look and the two key drawings (keys.rs).
pub fn draw(dev: &wgpu::Device) -> wgpu::BindGroupLayout {
    let fs = wgpu::ShaderStages::FRAGMENT;
    dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("frost draw"),
        entries: &[uniform(0, fs), storage(1, true, fs), storage(2, true, fs)],
    })
}

pub fn storage(
    binding: u32,
    read_only: bool,
    vis: wgpu::ShaderStages,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}
fn uniform(binding: u32, vis: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}
