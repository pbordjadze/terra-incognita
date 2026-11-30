//! A soak of the sea on the CPU: Sardines::frame() (lib.rs) with its camera, driven for many minutes with the
//! switches, the reader's dives, shakes and a finger dolphin, printing every 30 s how many fish are alive and in
//! the picture, the dolphins' roles and the frame times. Written by a reviewer; kept for the next one.
//!
//!     cargo run --release -p sardines --example soak -- [minutes, 30] [full|dives|idle]
use sardines::figures::{Laid, Laying, Pieces, View};
use sardines::hunters::{Flight, Hunters, Role};
use sardines::shoal::{self, Shoal, Threat};
use std::time::Instant;

const FPS: f64 = 24.0;
const WIDTH_M: f32 = 13.5;
const SURFACE_AT: f32 = 0.32;

struct Sim {
    shoal: Shoal,
    h: Hunters,
    threats: Vec<Threat>,
    ball: ([f32; 2], f32),
    pan: f32,
    frames: u64,
    size: [f32; 2],
    on: [bool; 3],
}

impl Sim {
    fn view(&self) -> View {
        let (w, h) = (self.size[0], self.size[1]);
        let scale = (w / WIDTH_M).min(h / (WIDTH_M * 2.0));
        View {
            origin: [w * 0.5 - self.pan * scale, h * SURFACE_AT],
            scale,
        }
    }
    fn half_width(&self) -> f32 {
        self.size[0] * 0.5 / self.view().scale
    }
    fn frame(&mut self) {
        let dt = (1.0 / FPS) as f32;
        self.h.threats(&mut self.threats, self.ball.0);
        self.shoal.pen = self.h.pen().filter(|_| self.shoal.keep_close);
        self.shoal.step(dt, &self.threats, self.ball.0);
        if self.frames.is_multiple_of(3) {
            self.ball = self.shoal.ball(Some(self.ball.0));
        }
        self.h.step(dt, &mut self.shoal, self.ball);
        let edge = shoal::W - WIDTH_M * 0.5;
        let at = match self.shoal.pen {
            Some(_) => self.ball.0[0],
            None => self.shoal.middle().map_or(self.ball.0[0], |m| m[0]),
        };
        let want = at.clamp(-edge, edge);
        self.pan += (want - self.pan) * (1.0 - (-dt / 2.0).exp());
        self.shoal.frame = [self.pan, self.half_width()];
        self.frames += 1;
        self.h.splashes.clear();
    }
    fn set_switch(&mut self, i: usize, on: bool) {
        self.on[i] = on;
        self.shoal.keep_close = self.on[0];
        self.h.together = self.on[1];
        self.shoal.held_up = self.on[1];
        self.h.diving = self.on[2];
    }
}

/// What the soak keeps count of as it goes.
#[derive(Default)]
struct Tally {
    worst_frame: f64,
    sum_frame: f64,
    max_laid: usize,
    max_bubbles: usize,
    max_dnorm_err: f32,
    /// seconds with fewer than half the fish in the picture, and within 6 m of the ball
    low_frame_secs: u64,
    low_ball_secs: u64,
    nan: bool,
    user_dives: u32,
    user_dives_landed: u32,
    times: Vec<f64>,
    /// fish taken since the last line: eaten (waiting 4 s or more), and otherwise lost
    eaten_win: u64,
    lost_win: u64,
}

/// The reader's doings: the switches' schedule, dives, shakes and a finger dolphin.
struct Script {
    full: bool,
    idle: bool,
    rng: u64,
    finger_until: Option<u64>,
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let minutes: f64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(30.0);
    let mode = a.get(2).cloned().unwrap_or_else(|| "full".into());
    let pieces = Pieces::load(
        &std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/data/figures.json")).unwrap(),
    )
    .unwrap();
    let at = [0.0, shoal::HELD];
    let mut s = Sim {
        shoal: Shoal::new(sardines::FISH, at, sardines::SEED),
        h: Hunters::new(at, 0xD01F_1105),
        threats: Vec::new(),
        ball: (at, 3.0),
        pan: 0.0,
        frames: 0,
        size: [1179.0, 2556.0],
        on: [true; 3],
    };
    warm(&mut s);
    let total = (minutes * 60.0 * FPS) as u64;
    let mut script = Script {
        full: mode == "full",
        idle: mode == "idle",
        rng: 12345,
        finger_until: None,
    };
    let mut tally = Tally::default();
    for i in 0..total {
        if i.is_multiple_of(24) {
            script.second(&mut s, &mut tally, i);
        }
        script.finger(&mut s, i);
        step(&mut s, &mut tally);
        if i.is_multiple_of(24) {
            look(&s, &pieces, &mut tally, i as f64 / FPS);
        }
    }
    report(&tally, total);
}

/// The run-ahead: 720 frames, the last 192 calm, in slices of 4 (lib.rs's SLICE), timed.
fn warm(s: &mut Sim) {
    let run_ahead = 720u32;
    let calm = 192u32;
    let mut worst_slice = 0.0f64;
    let mut warmed = 0;
    while warmed < run_ahead {
        let t0 = Instant::now();
        for k in 0..4 {
            if warmed + k + calm > run_ahead {
                s.h.next_dive = s.h.next_dive.max(2.5);
                s.h.next_charge = s.h.next_charge.max(8.0);
            }
            s.frame();
        }
        warmed += 4;
        let took = t0.elapsed().as_secs_f64();
        if warmed <= 60 || took > 0.008 {
            println!("slice to {} {:.2} ms", warmed, took * 1e3);
        }
        worst_slice = worst_slice.max(took);
    }
    println!(
        "warm: worst slice of 4 frames {:.2} ms (host)",
        worst_slice * 1e3
    );
}

impl Script {
    /// What happens at the start of each second: the switches, a dive every 20 s, a shake each minute, a finger
    /// dolphin twice.
    fn second(&mut self, s: &mut Sim, tally: &mut Tally, i: u64) {
        let sec = i as f64 / FPS;
        let si = sec as u64;
        if self.full {
            switches(s, si, sec);
        }
        if self.idle {
            return;
        }
        if si % 20 == 7 {
            self.dive(s, tally);
        }
        if si % 60 == 33 {
            s.h.rise();
        }
        // a finger dolphin at minute 9.5 for 20 s (keep together switching off at 10 after release), and at 20
        if si == 9 * 60 + 30 || si == 20 * 60 {
            self.finger_until = Some(i + 20 * 24);
        }
    }

    /// A reader's dive: hold in the sky above the ball, draw down.
    fn dive(&mut self, s: &mut Sim, tally: &mut Tally) {
        let x = s.ball.0[0] + (shoal::rand(&mut self.rng) - 0.5) * 6.0;
        s.h.hold_gannet(Some([x, 3.0]), [0.0, -1.0]);
        s.h.hold_gannet(None, [0.1, -1.0]);
        tally.user_dives += 1;
        if s.h
            .gannets
            .iter()
            .any(|g| g.yours && !matches!(g.flight, Flight::Soar))
        {
            tally.user_dives_landed += 1;
        }
    }

    /// The finger dolphin, held weaving beside the ball, then let go.
    fn finger(&mut self, s: &mut Sim, i: u64) {
        let Some(u) = self.finger_until else { return };
        if i < u {
            let p = [s.ball.0[0] + 3.0 * ((i as f32) * 0.02).sin(), s.ball.0[1]];
            s.h.finger_dolphin(Some(p));
        } else {
            s.h.finger_dolphin(None);
            self.finger_until = None;
        }
    }
}

/// The switches as the schedule wants them at second `si`: keep close off 5-7 min, together off 10-12 min,
/// diving off 15-17, all off 22-24.
fn switches(s: &mut Sim, si: u64, sec: f64) {
    let m = si / 60;
    let all_off = (22..24).contains(&m);
    let want = [
        !(5..7).contains(&m) && !all_off,
        !(10..12).contains(&m) && !all_off,
        !(15..17).contains(&m) && !all_off,
    ];
    for (k, &w) in want.iter().enumerate() {
        if w != s.on[k] {
            s.set_switch(k, w);
            println!("t {:6.0}s  switch {} -> {}", sec, k, w);
        }
    }
}

/// One frame, timed, with the fish it took counted and every fish checked.
fn step(s: &mut Sim, tally: &mut Tally) {
    let before: Vec<bool> = s.shoal.fish.iter().map(|f| f.alive).collect();
    let t0 = Instant::now();
    s.frame();
    let el = t0.elapsed().as_secs_f64();
    tally.times.push(el);
    for (k, f) in s.shoal.fish.iter().enumerate() {
        if before[k] && !f.alive {
            if f.wait >= 3.95 {
                tally.eaten_win += 1;
            } else {
                tally.lost_win += 1;
            }
        }
    }
    tally.worst_frame = tally.worst_frame.max(el);
    tally.sum_frame += el;
    for f in &s.shoal.fish {
        if !f.p[0].is_finite() || !f.p[1].is_finite() || !f.d[0].is_finite() {
            tally.nan = true;
        }
        let n = (f.d[0] * f.d[0] + f.d[1] * f.d[1]).sqrt();
        tally.max_dnorm_err = tally.max_dnorm_err.max((n - 1.0).abs());
    }
    tally.max_bubbles = tally.max_bubbles.max(s.h.bubbles.len());
}

/// Once a second: the figures laid, the fish in the picture and near the ball, and every 30 s a line of it.
fn look(s: &Sim, pieces: &Pieces, tally: &mut Tally, sec: f64) {
    let laid = lay(s, pieces, tally);
    let v = s.view();
    let hw = s.half_width();
    let depth = s.size[1] * (1.0 - SURFACE_AT) / v.scale;
    let live = || s.shoal.fish.iter().filter(|f| f.alive);
    let alive = live().count();
    let inframe = live()
        .filter(|f| (f.p[0] - s.pan).abs() < hw && f.p[1] > -depth)
        .count();
    let (c, r) = s.ball;
    let inball = live()
        .filter(|f| (f.p[0] - c[0]).hypot(f.p[1] - c[1]) < 6.0)
        .count();
    if inframe < sardines::FISH / 2 {
        tally.low_frame_secs += 1;
    }
    if inball < sardines::FISH / 2 {
        tally.low_ball_secs += 1;
    }
    if !(sec as u64).is_multiple_of(30) {
        return;
    }
    println!(
        "   eaten/30s {} lost/30s {}",
        tally.eaten_win, tally.lost_win
    );
    tally.eaten_win = 0;
    tally.lost_win = 0;
    println!(
        "t {:6.0}s on {:?} ball ({:6.2},{:6.2}) r {:5.2} alive {} inframe {} within6m {} pan {:6.2} hold ({:6.2},{:6.2}) roles h/c/ch/f {:?} bubbles {} laid {} gannets {:?}",
        sec, s.on, c[0], c[1], r, alive, inframe, inball, s.pan, s.h.hold[0], s.h.hold[1], roles(s),
        s.h.bubbles.len(), laid, flights(s)
    );
}

/// The figures of one exposure laid as the toy lays them: how many, with any not finite noted.
fn lay(s: &Sim, pieces: &Pieces, tally: &mut Tally) -> usize {
    let v = s.view();
    let mut l = Laying {
        pieces,
        out: Vec::new(),
    };
    let t = (s.frames as f64 / FPS) as f32;
    sardines::pose::Far::new(110, 0xFA4).lay(&mut l, &v, t);
    sardines::pose::shark(&mut l, &v, &s.h);
    sardines::pose::sardines(&mut l, &v, &s.shoal);
    sardines::pose::dolphins(&mut l, &v, &s.h);
    sardines::pose::gannets(&mut l, &v, &s.h);
    sardines::pose::bits(&mut l, &v, &s.h);
    tally.max_laid = tally.max_laid.max(l.out.len());
    let finite = |x: &Laid| {
        x.at[0].is_finite() && x.at[1].is_finite() && x.ax[0].is_finite() && x.ay[1].is_finite()
    };
    if !l.out.iter().all(finite) {
        tally.nan = true;
    }
    l.out.len()
}

/// The dolphins by role: herding, charging, chasing, a finger's.
fn roles(s: &Sim) -> [u32; 4] {
    s.h.dolphins.iter().fold([0; 4], |mut acc, d| {
        acc[match d.role {
            Role::Herd(_) => 0,
            Role::Charge(..) => 1,
            Role::Chase(_) => 2,
            Role::Finger(_) => 3,
        }] += 1;
        acc
    })
}

/// Each gannet's flight, a letter each: Soaring, Folding, falling, Under, Rising, resting.
fn flights(s: &Sim) -> String {
    s.h.gannets
        .iter()
        .map(|g| match g.flight {
            Flight::Soar => 'S',
            Flight::Fold(_) => 'F',
            Flight::Fall => 'f',
            Flight::Under(_) => 'U',
            Flight::Rise => 'R',
            Flight::Rest(_) => 'r',
        })
        .collect()
}

/// The soak's totals and frame times.
fn report(tally: &Tally, total: u64) {
    println!(
        "frames {} mean {:.3} ms worst {:.3} ms (host); max laid {} (CAP 8192); max bubbles {}; max |d|-1 {:.2e}; NaN {}",
        total, tally.sum_frame / total as f64 * 1e3, tally.worst_frame * 1e3, tally.max_laid, tally.max_bubbles,
        tally.max_dnorm_err, tally.nan
    );
    let mut times = tally.times.clone();
    times.sort_by(|a, b| a.total_cmp(b));
    let n = times.len();
    println!(
        "frame p50 {:.3} p99 {:.3} p999 {:.3} max {:.3} ms",
        times[n / 2] * 1e3,
        times[n * 99 / 100] * 1e3,
        times[n * 999 / 1000] * 1e3,
        times[n - 1] * 1e3
    );
    println!(
        "seconds with < half the fish in frame: {}; with < half within 6 m of ball: {}; user dives {}, began {}",
        tally.low_frame_secs, tally.low_ball_secs, tally.user_dives, tally.user_dives_landed
    );
}
