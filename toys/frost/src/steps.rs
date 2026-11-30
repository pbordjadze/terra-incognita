//! The automaton's steps, each a grow and a claim. They once ran over all of every grid, though a
//! crystal changes only within `MARGIN` cells of its reach and a step freezes only a few cells: on a
//! phone the idle cells are cheap, but where the GPU is the CPU (Mesa's lavapipe, a browser without one)
//! they were most of the frame. Now, in frost.wgsl:
//!
//! - `size`, before a frame's steps, sizes for each crystal the square round its grid's middle that its
//!   reach leaves room for, with room for the most steps a frame takes, and `grow` runs over that alone
//!   (a dispatch a crystal, told which by a dynamic offset);
//! - `grow` lists the cells it froze, `tally` counts them, and `claim_list` claims just those (`claim`,
//!   over the window, only if more froze than the list holds).
//!
//! The dispatches are indirect, sized on the GPU, so the reach is never a readback behind. Every cell
//! left out is one the old passes left alone too, and a claim is atomic minimums, maximums and sums in
//! any order, so the frost is the same.

use toy_kit::Gpu;

use crate::SLOTS;

/// The cells a step's list holds (frost.wgsl's FROZE_CAP).
const FROZE_CAP: u64 = 65536;

pub struct Steps {
    /// The dispatches' sizes: the window's (then its half-width), claim_list's, claim's (frost.wgsl's
    /// `Args`).
    args: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// Each slot's number, 256 bytes apart, bound for grow with an offset.
    growing: wgpu::BindGroup,
    /// The list of frozen cells (the sim's binding 8).
    pub froze: wgpu::Buffer,
    /// The layouts of the args' group and the slot's, for the pipelines (`Pipes`).
    pub layouts: [wgpu::BindGroupLayout; 2],
}

/// The steps' pipelines, compiled apart from the buffers (off the frame, with the rest of Frost's).
pub struct Pipes {
    size: wgpu::ComputePipeline,
    tally: wgpu::ComputePipeline,
    grow: wgpu::ComputePipeline,
    claim: wgpu::ComputePipeline,
    claim_list: wgpu::ComputePipeline,
}

impl Pipes {
    pub fn new(
        dev: &wgpu::Device,
        sim: &wgpu::BindGroupLayout,
        [layout, one_slot]: &[wgpu::BindGroupLayout; 2],
        shader: &wgpu::ShaderModule,
    ) -> Pipes {
        let compute = |entry: &str, layouts: &[Option<&wgpu::BindGroupLayout>]| {
            let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(entry),
                bind_group_layouts: layouts,
                immediate_size: 0,
            });
            dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: Some(&pl),
                module: shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let (both, one) = ([Some(sim), Some(layout)], [Some(sim)]);
        Pipes {
            size: compute("size", &both),
            tally: compute("tally", &both),
            grow: compute("grow", &[Some(sim), Some(one_slot)]),
            claim: compute("claim", &one),
            claim_list: compute("claim_list", &one),
        }
    }
}

impl Steps {
    pub fn new(gpu: &Gpu) -> Steps {
        let dev = &gpu.device;
        let buffer = |label, size, usage| {
            gpu.buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage,
                mapped_at_creation: false,
            })
        };
        let storage = wgpu::BufferUsages::STORAGE;
        let args = buffer(
            "frost args",
            48 + 16 * SLOTS as u64,
            storage | wgpu::BufferUsages::INDIRECT,
        );
        let froze = buffer("frost froze", FROZE_CAP * 4, storage);
        toy_kit::budget::count(FROZE_CAP * 4);
        let layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frost args"),
            entries: &[crate::layout::storage(
                0,
                false,
                wgpu::ShaderStages::COMPUTE,
            )],
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frost args"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: args.as_entire_binding(),
            }],
        });
        let slots: Vec<u8> = (0..SLOTS as u32)
            .flat_map(|k| (0..64).flat_map(move |w| if w == 0 { k } else { 0 }.to_le_bytes()))
            .collect();
        let slots = wgpu::util::DeviceExt::create_buffer_init(
            &**dev,
            &wgpu::util::BufferInitDescriptor {
                label: Some("frost slots"),
                contents: &slots,
                usage: wgpu::BufferUsages::UNIFORM,
            },
        );
        let one_slot = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frost growing"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::COMPUTE,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(4),
                },
                count: None,
            }],
        });
        let growing = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frost growing"),
            layout: &one_slot,
            entries: &[wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &slots,
                    offset: 0,
                    size: wgpu::BufferSize::new(4),
                }),
            }],
        });
        Steps {
            layouts: [layout, one_slot],
            args,
            bind,
            growing,
            froze,
        }
    }

    /// `n` steps from the grids bound as `binds[parity]`, in a pass of their own; gives the parity after.
    pub fn run(
        &self,
        pipes: &Pipes,
        enc: &mut wgpu::CommandEncoder,
        binds: &[wgpu::BindGroup; 2],
        mut parity: usize,
        n: u32,
    ) -> usize {
        let mut cp = enc.begin_compute_pass(&Default::default());
        cp.set_bind_group(1, &self.bind, &[]);
        cp.set_bind_group(0, &binds[parity], &[]);
        cp.set_pipeline(&pipes.size);
        cp.dispatch_workgroups(1, 1, 1);
        for _ in 0..n {
            cp.set_bind_group(0, &binds[parity], &[]);
            cp.set_pipeline(&pipes.grow);
            for k in 0..SLOTS as u32 {
                cp.set_bind_group(1, &self.growing, &[k * 256]);
                cp.dispatch_workgroups_indirect(&self.args, 48 + 16 * k as u64);
            }
            // (group 1 is the args again, for tally; grow had its slot there)
            cp.set_bind_group(1, &self.bind, &[]);
            cp.set_pipeline(&pipes.tally);
            cp.dispatch_workgroups(1, 1, 1);
            cp.set_pipeline(&pipes.claim_list);
            cp.dispatch_workgroups_indirect(&self.args, 16);
            cp.set_pipeline(&pipes.claim);
            cp.dispatch_workgroups_indirect(&self.args, 32);
            parity = 1 - parity;
        }
        parity
    }
}
