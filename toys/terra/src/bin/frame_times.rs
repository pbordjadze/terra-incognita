//! Terra's frames as a reader meets them, whole: for each toy it holds, its card raised and the toy opened
//! as a touch would (`Terra::open_toy`, warmed in frame-sized slices by the device's clock as on the phone),
//! played with a finger for a few seconds, then left by the Earth mark; and the Earth itself, turned. Every
//! frame is timed in three parts: the CPU's (the finger and the update), the draw's encoding (the CPU's part
//! of drawing: buffers written, passes recorded, submitted) and the GPU's (waited for, on Mesa's lavapipe:
//! the CPU rasterises, so it counts what each pixel costs, a phone's GPU doing the same work far faster).
//! The monkey (`<toy>-check chaos`) times only the first; this one is for the toys whose cost is in the
//! drawing, and for the frames around an opening, where a first draw makes its pipelines and fills its
//! caches.
//!
//!     python3 ../tools/toys/assets.py terra --link
//!     cargo run -p terra --bin terra-frame-times --release [-- [--ppp 2] [--seconds 6] [--slow] [<toy id>…]]
//!
//! Columns, in milliseconds: `open` the worst whole frame from the touch to a second after the toy settled
//! (a first draw's stall shows here); `cpu` the inside frames' 1-in-100 for the finger and the update;
//! `draw` their median and 1-in-100 for the drawing, encoded and waited for (lavapipe runs much of a
//! submission inside `submit`, so the two are one figure here); `worst` the inside's single worst whole frame;
//! `leave` the worst whole frame leaving and putting the card away. Lavapipe's drawing is for ranking the
//! toys against each other, not a phone's number. Run on a quiet machine: a build beside it doubles every
//! figure; `--ppp 1` is four times quicker than the phone's 3 and ranks the same. Run it twice: lavapipe
//! compiles a shader at its first draw and keeps it in Mesa's cache (`~/.cache/mesa_shader_cache`), so a
//! first run's `open` holds seconds-long stalls (Swell 3.4 s, Huddle 1.8 s, the Earth 0.5 s, Nov 30) that a
//! second run doesn't; `--slow` shows where.
use std::time::Instant;
use toy_kit::{block_on, check, Ctx, DirAssets, Gpu, Host, Phase, PointerEvent};

const DT: f64 = 1.0 / 60.0;

#[derive(Default)]
struct Parts {
    cpu: Vec<f64>,
    enc: Vec<f64>,
    gpu: Vec<f64>,
}

impl Parts {
    fn whole(&self) -> impl Iterator<Item = f64> + '_ {
        (0..self.cpu.len()).map(|i| self.cpu[i] + self.enc[i] + self.gpu[i])
    }
    fn draw(&self) -> Vec<f64> {
        (0..self.enc.len())
            .map(|i| self.enc[i] + self.gpu[i])
            .collect()
    }
    fn worst(&self) -> f64 {
        self.whole().fold(0.0, f64::max)
    }
}

fn pct(v: &[f64], q: f64) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s.get(((s.len().max(1) - 1) as f64 * q).round() as usize)
        .copied()
        .unwrap_or(0.0)
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

struct Run {
    host: Host<terra::Terra>,
    target: toy_kit::Offscreen,
    t: f64,
    points: [f64; 2],
    /// `--slow`: each frame over 50 ms printed, its parts apart (where an opening's stall is)
    slow: bool,
}

impl Run {
    /// One frame at 60 Hz, with whatever the finger does in it, timed into `into`.
    fn frame(&mut self, finger: Option<(Phase, [f64; 2])>, into: &mut Parts) {
        self.t += DT;
        let c = Instant::now();
        if let Some((phase, [x, y])) = finger {
            let t = self.t;
            self.host.pointer(PointerEvent {
                id: 1,
                phase,
                x,
                y,
                t,
            });
        }
        self.host.update(self.t);
        let _ = self.host.take_events();
        into.cpu.push(ms(c));
        let e = Instant::now();
        self.host.draw(&self.target.view);
        into.enc.push(ms(e));
        let g = Instant::now();
        let _ = self
            .host
            .ctx
            .gpu
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        into.gpu.push(ms(g));
        let n = into.cpu.len() - 1;
        let whole = into.cpu[n] + into.enc[n] + into.gpu[n];
        if self.slow && whole > 50.0 {
            println!(
                "    {:.2} s: {whole:.0} ms (cpu {:.0}, encoding {:.0}, gpu {:.0})",
                self.t, into.cpu[n], into.enc[n], into.gpu[n]
            );
        }
    }

    fn anchor(&self, name: &str) -> Option<[f64; 2]> {
        self.host
            .anchors()
            .into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, p)| p)
    }

    /// A finger dragged in a slow loop round the middle for `seconds`, lifted for a beat every second.
    fn play(&mut self, seconds: f64, into: &mut Parts) {
        let [w, h] = self.points;
        let n = (seconds / DT) as usize;
        for i in 0..n {
            let k = i % 60;
            let a = i as f64 * DT * 1.3;
            let p = [
                w * (0.5 + 0.25 * a.cos()),
                h * (0.5 + 0.2 * (a * 0.7).sin()),
            ];
            let phase = match k {
                0 => Some(Phase::Down),
                1..=44 => Some(Phase::Move),
                45 => Some(Phase::Up),
                _ => None,
            };
            self.frame(phase.map(|ph| (ph, p)), into);
        }
    }

    fn tap(&mut self, at: [f64; 2], into: &mut Parts) {
        self.frame(Some((Phase::Down, at)), into);
        self.frame(Some((Phase::Up, at)), into);
    }

    /// The card, if one is up, swiped down as a reader puts it away; whether there was one.
    fn card_away(&mut self, into: &mut Parts) -> bool {
        let Some(at) = self.anchor("card") else {
            return false;
        };
        self.frame(Some((Phase::Down, at)), into);
        self.frame(Some((Phase::Move, [at[0], at[1] + 120.0])), into);
        self.frame(Some((Phase::Up, [at[0], at[1] + 120.0])), into);
        true
    }

    fn idle(&mut self, seconds: f64, into: &mut Parts) {
        for _ in 0..(seconds / DT) as usize {
            self.frame(None, into);
        }
    }
}

fn args() -> (f64, f64, bool, Vec<String>) {
    let (mut ppp, mut seconds, mut slow, mut ids) = (3.0, 6.0, false, Vec::new());
    let mut a = std::env::args().skip(1);
    while let Some(x) = a.next() {
        match x.as_str() {
            "--ppp" => ppp = a.next().and_then(|v| v.parse().ok()).unwrap_or(ppp),
            "--seconds" => seconds = a.next().and_then(|v| v.parse().ok()).unwrap_or(seconds),
            "--slow" => slow = true,
            _ => ids.push(x),
        }
    }
    (ppp, seconds, slow, ids)
}

fn main() -> anyhow::Result<()> {
    let (ppp, seconds, slow, want) = args();
    // the device's own (not `check::gpu`, whose headless clock warms a toy all at once): Terra warms the
    // opening toy in frame-sized slices here, as on the phone
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::VULKAN | wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let gpu = block_on(Gpu::new(&instance, None))?;
    let points = [390.0, 844.0];
    let (w, h) = (
        (points[0] * ppp).round() as u32,
        (points[1] * ppp).round() as u32,
    );
    let ctx = Ctx::new(
        gpu.clone(),
        Box::new(DirAssets(check::assets_dir("terra"))),
        w,
        h,
        ppp,
    );
    let t0 = Instant::now();
    let host = Host::<terra::Terra>::new(ctx)?;
    println!("Terra opened in {:.0} ms at {w}x{h}", ms(t0));
    let mut run = Run {
        host,
        target: toy_kit::Offscreen::new(&gpu, w, h),
        t: 0.0,
        points,
        slow,
    };
    run.host.update(0.0);
    let mut earth = Parts::default();
    run.idle(2.0, &mut earth);
    run.play(seconds, &mut earth);
    println!(
        "{:<12} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7}  ms",
        "", "open", "cpu", "draw", "draw99", "worst", "leave"
    );
    let row = |id: &str, open: f64, p: &Parts, leave: f64| {
        println!(
            "{id:<12} {open:7.1} {:7.1} {:7.1} {:7.1} {:7.1} {leave:7.1}",
            pct(&p.cpu, 0.99),
            pct(&p.draw(), 0.5),
            pct(&p.draw(), 0.99),
            p.worst()
        );
    };
    row("(the Earth)", 0.0, &earth, 0.0);
    for door in terra::doors::doors() {
        if !want.is_empty() && !want.iter().any(|w| w == door.id) {
            continue;
        }
        if slow {
            println!("  {} at {:.2} s:", door.id, run.t);
        }
        let mut opening = Parts::default();
        // a card left up (the Earth's turn above taps a light, and an update's new light beckons) would keep
        // the passage from raising this toy's: put away first, outside the timing
        if run.card_away(&mut Parts::default()) {
            run.idle(1.5, &mut Parts::default());
        }
        run.host.toy.open_toy(door.id);
        // the card at 1 s, in at 1.6 s; inside once the Earth mark is a place (with a bound, for a toy
        // that never settles)
        let mut waited = 0.0;
        while run.anchor("earth").is_none() && waited < 20.0 {
            run.idle(0.1, &mut opening);
            waited += 0.1;
        }
        if waited >= 20.0 {
            println!("{:<12} never opened", door.id);
            continue;
        }
        run.idle(1.0, &mut opening);
        let mut inside = Parts::default();
        run.play(seconds, &mut inside);
        let mut leaving = Parts::default();
        if let Some(at) = run.anchor("earth") {
            run.tap(at, &mut leaving);
        }
        run.idle(2.0, &mut leaving);
        // the toy's card stays up over the Earth: swiped away, as a reader would, before the next
        run.card_away(&mut leaving);
        run.idle(1.5, &mut leaving);
        row(door.id, opening.worst(), &inside, leaving.worst());
    }
    Ok(())
}
