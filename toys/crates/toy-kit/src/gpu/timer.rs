//! The GPU's own time for a frame (Dec 29 2026, for the visits' `gpu_ms`: frames a second stop at the screen's
//! 60, so a toy that only just keeps up reads the same as one with room to spare). The frame core (`frame.rs`)
//! writes a timestamp in a compute pass of one empty workgroup before the host draws and another after it, on
//! the same queue, and reads the two back a few frames later, never waiting: the time on the GPU's clock from
//! the frame's first work to its last. Where the GPU is the bottleneck that is its own time; where it is idle,
//! the CPU's time making the frame's work is in it too (the first stamp runs at once, then the GPU waits for the
//! toy's), so it reads as the frame's whole cost, an upper bound on the GPU's. (A pass with no work at all can
//! leave a Metal counter unwritten, wgpu-hal's metal/command.rs says: hence the one workgroup.) Only where the device offers WebGPU's `timestamp-query` (Metal on Apple's
//! GPUs, Vulkan, WebGPU in Safari 26 and Chrome 144); elsewhere (WebGL2, a GPU without it) it measures nothing.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use super::Gpu;

/// Readings in flight at once: a slot is busy from its frame until the GPU has written it back.
const SLOTS: usize = 4;
const FREE: u8 = 0;
const FLYING: u8 = 1;
const READY: u8 = 2;

/// A workgroup that does nothing, for the stamps' passes to hold.
const NOTHING: &str = "@compute @workgroup_size(1) fn main() {}";

struct Slot {
    set: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    read: wgpu::Buffer,
    state: Arc<AtomicU8>,
}

/// The timer, or nothing where the device can't time.
pub struct Timer {
    slots: Vec<Slot>,
    /// Nanoseconds a tick (`Queue::get_timestamp_period`).
    period: f64,
    /// The slot this frame writes, between `begin` and `end`.
    open: Option<usize>,
    nothing: wgpu::ComputePipeline,
}

impl Timer {
    pub fn new(gpu: &Gpu) -> Option<Timer> {
        if !gpu
            .device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
        {
            return None;
        }
        let d = &gpu.device;
        let module = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame time"),
            source: wgpu::ShaderSource::Wgsl(NOTHING.into()),
        });
        let nothing = d.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("frame time"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let slots = (0..SLOTS)
            .map(|_| Slot {
                set: d.create_query_set(&wgpu::QuerySetDescriptor {
                    label: Some("frame time"),
                    ty: wgpu::QueryType::Timestamp,
                    count: 2,
                }),
                resolve: d.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("frame time"),
                    size: 16,
                    usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
                    mapped_at_creation: false,
                }),
                read: d.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("frame time read"),
                    size: 16,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(FREE)),
            })
            .collect();
        Some(Timer {
            slots,
            period: gpu.queue.get_timestamp_period() as f64,
            open: None,
            nothing,
        })
    }

    /// Before the frame's work: its first timestamp (none if every slot is still in flight: that frame isn't
    /// timed).
    pub fn begin(&mut self, gpu: &Gpu) {
        self.open = self
            .slots
            .iter()
            .position(|s| s.state.load(Ordering::Acquire) == FREE);
        if let Some(i) = self.open {
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            stamp(&mut enc, &self.slots[i].set, 0, &self.nothing);
            gpu.queue.submit([enc.finish()]);
        }
    }

    /// After the frame's work: its last timestamp, sent back to be read in a later frame.
    pub fn end(&mut self, gpu: &Gpu) {
        let Some(i) = self.open.take() else { return };
        let s = &self.slots[i];
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        stamp(&mut enc, &s.set, 1, &self.nothing);
        enc.resolve_query_set(&s.set, 0..2, &s.resolve, 0);
        enc.copy_buffer_to_buffer(&s.resolve, 0, &s.read, 0, 16);
        gpu.queue.submit([enc.finish()]);
        s.state.store(FLYING, Ordering::Release);
        let state = s.state.clone();
        s.read.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            state.store(if r.is_ok() { READY } else { FREE }, Ordering::Release)
        });
    }

    /// The frames read back since the last call, in milliseconds (one that makes no sense, a tick count gone
    /// backwards or a second long, is dropped).
    pub fn take(&mut self, gpu: &Gpu) -> Vec<f64> {
        // (native: the map callbacks run on a poll; the web runs them itself)
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        let mut out = Vec::new();
        for s in &self.slots {
            if s.state.load(Ordering::Acquire) != READY {
                continue;
            }
            let ticks = {
                let Ok(data) = s.read.slice(..).get_mapped_range() else {
                    continue;
                };
                let t = |i: usize| {
                    u64::from_le_bytes(data[i * 8..i * 8 + 8].try_into().unwrap_or([0; 8]))
                };
                t(1).checked_sub(t(0))
            };
            s.read.unmap();
            s.state.store(FREE, Ordering::Release);
            let ms = ticks.map(|n| n as f64 * self.period / 1e6);
            if let Some(ms) = ms.filter(|m| *m > 0.0 && *m < 1000.0) {
                out.push(ms);
            }
        }
        out
    }
}

/// One timestamp at `index`, in a pass of its own that does nothing else (one empty workgroup).
fn stamp(
    enc: &mut wgpu::CommandEncoder,
    set: &wgpu::QuerySet,
    index: u32,
    nothing: &wgpu::ComputePipeline,
) {
    let mut pass = enc.begin_compute_pass(&wgpu::ComputePassDescriptor {
        label: Some("frame time"),
        timestamp_writes: Some(wgpu::ComputePassTimestampWrites {
            query_set: set,
            beginning_of_pass_write_index: Some(index),
            end_of_pass_write_index: None,
        }),
    });
    pass.set_pipeline(nothing);
    pass.dispatch_workgroups(1, 1, 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the GPU times (Mesa's lavapipe does), a frame of work reads back as a time.
    #[test]
    fn a_frame_reads_back_as_milliseconds() {
        let Some(gpu) = crate::gpu::shared() else {
            return;
        };
        let Some(mut t) = Timer::new(&gpu) else {
            eprintln!("this GPU has no timestamps: nothing timed");
            return;
        };
        t.begin(&gpu);
        t.end(&gpu);
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let ms = t.take(&gpu);
        // (lavapipe: about a third of a millisecond between two empty passes)
        assert_eq!(ms.len(), 1, "{ms:?}");
        assert!(ms[0] > 0.0 && ms[0] < 1000.0, "{ms:?}");
        // the slot is free again: the next frame is timed too
        t.begin(&gpu);
        assert!(t.open.is_some());
    }
}
