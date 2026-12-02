//! What froze, read back from the GPU each frame: the stats buffer's few words (each slot's reach and
//! count, then the probe's). In the headless check at once, the same on every run. On a device and in a
//! browser a frame or two late (the last words read stand in meanwhile), and the probe's answer is fresh
//! only once a copy made after it has come back: waiting for the GPU in the frame would hold the CPU until
//! every step it was given had run, the frame's update and the GPU's work one after the other instead of
//! side by side (each frame's update stalled on the main thread, the steam press's perf sweep, Nov 30).

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use toy_kit::Gpu;

pub struct Readback {
    buffer: wgpu::Buffer,
    size: u64,
    late: Late,
    /// A test's: read late as on a device, though the process is the headless check (`toy_kit::check::gpu`).
    #[cfg(test)]
    pub as_on_a_device: bool,
}

/// The late readback: 0 idle, 1 mapping, 2 mapped; the copies made, the one the probe needs.
struct Late {
    state: Arc<AtomicU8>,
    last: Vec<u32>,
    copies: u64,
    copy_in_flight: u64,
    probe_from: u64,
    have: u64,
}

impl Readback {
    pub fn new(gpu: &Gpu, size: u64) -> Readback {
        let buffer = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("frost readback"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Readback {
            buffer,
            size,
            late: Late {
                state: Default::default(),
                last: vec![0; size as usize / 4],
                copies: 0,
                copy_in_flight: 0,
                probe_from: 0,
                have: 0,
            },
            #[cfg(test)]
            as_on_a_device: false,
        }
    }

    /// A finger was set down: the probe that runs at this frame's update is fresh once this frame's copy (or a
    /// later one) is read. Asked once a finger, never each frame the probe runs: on a device each new asking
    /// moved the answer a copy further on, so it never came, and the finger never melted (fixed Dec 1).
    pub fn probed(&mut self) {
        self.late.probe_from = self.late.copies + 1;
    }

    /// Copies `stats` back, submits `enc`, and gives the words and whether the probe's are fresh: at once
    /// in the headless check (no `work_clock`: its frames must come out the same on every run), a frame or
    /// two late everywhere else.
    pub fn read(
        &mut self,
        gpu: &Gpu,
        enc: wgpu::CommandEncoder,
        stats: &wgpu::Buffer,
    ) -> (Vec<u32>, bool) {
        #[cfg(test)]
        if self.as_on_a_device {
            return self.read_late(gpu, enc, stats);
        }
        if cfg!(not(target_arch = "wasm32")) && toy_kit::work_clock().is_none() {
            self.read_now(gpu, enc, stats)
        } else {
            self.read_late(gpu, enc, stats)
        }
    }

    fn read_now(
        &mut self,
        gpu: &Gpu,
        mut enc: wgpu::CommandEncoder,
        stats: &wgpu::Buffer,
    ) -> (Vec<u32>, bool) {
        enc.copy_buffer_to_buffer(stats, 0, &self.buffer, 0, self.size);
        gpu.queue.submit([enc.finish()]);
        let slice = self.buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        let counts = bytemuck::cast_slice(&slice.get_mapped_range().expect("mapped")).to_vec();
        self.buffer.unmap();
        (counts, true)
    }

    fn read_late(
        &mut self,
        gpu: &Gpu,
        mut enc: wgpu::CommandEncoder,
        stats: &wgpu::Buffer,
    ) -> (Vec<u32>, bool) {
        // (natively a mapping's callback runs only when the device is polled: asked, never waited for;
        // a browser runs it from its own event loop)
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        let l = &mut self.late;
        if l.state.load(Ordering::Acquire) == 2 {
            if let Ok(view) = self.buffer.slice(..).get_mapped_range() {
                l.last = bytemuck::cast_slice(&view).to_vec();
                l.have = l.copy_in_flight;
            }
            self.buffer.unmap();
            l.state.store(0, Ordering::Release);
        }
        let copying = l.state.load(Ordering::Acquire) == 0;
        if copying {
            l.copies += 1;
            l.copy_in_flight = l.copies;
            enc.copy_buffer_to_buffer(stats, 0, &self.buffer, 0, self.size);
        }
        gpu.queue.submit([enc.finish()]);
        if copying {
            l.state.store(1, Ordering::Release);
            let state = l.state.clone();
            self.buffer
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |r| {
                    state.store(if r.is_ok() { 2 } else { 0 }, Ordering::Release);
                });
        }
        (l.last.clone(), l.probe_from <= l.have)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn stats(gpu: &Gpu, words: &[u32]) -> wgpu::Buffer {
        let b = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stats"),
            size: (words.len() * 4) as u64,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&b, 0, bytemuck::cast_slice(words));
        b
    }

    fn enc(gpu: &Gpu) -> wgpu::CommandEncoder {
        gpu.device.create_command_encoder(&Default::default())
    }

    /// On a device the frame never waits for the GPU: the words come a frame or more late (zeros stand in
    /// at first), and the probe's answer is fresh only once a copy made after it is back. Needs a GPU
    /// (Mesa's lavapipe will do).
    #[test]
    fn late_reads_come_back_without_a_wait() {
        let gpu = toy_kit::check::gpu().expect("a GPU");
        let words = [7u32, 11, 13, 17];
        let s = stats(&gpu, &words);
        let mut r = Readback::new(&gpu, 16);
        r.probed();
        let (first, fresh) = r.read_late(&gpu, enc(&gpu), &s);
        assert_eq!(first, vec![0; 4], "the stand-in, not a wait for the GPU");
        assert!(!fresh);
        let mut got = None;
        for _ in 0..1000 {
            let (w, fresh) = r.read_late(&gpu, enc(&gpu), &s);
            if fresh {
                got = Some(w);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert_eq!(got, Some(words.to_vec()), "the copy came back");
    }

    /// The headless check reads at once, so its frames are the same on every run.
    #[test]
    fn the_check_reads_at_once() {
        let gpu = toy_kit::check::gpu().expect("a GPU");
        let s = stats(&gpu, &[1, 2, 3, 4]);
        let mut r = Readback::new(&gpu, 16);
        assert_eq!(r.read(&gpu, enc(&gpu), &s), (vec![1, 2, 3, 4], true));
    }
}
