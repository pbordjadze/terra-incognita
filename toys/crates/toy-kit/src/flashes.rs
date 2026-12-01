//! Flashes, measured as WCAG 2.3.1 and Ofcom's guidance count them, so a toy can't set off a seizure.
//!
//! A frame's pixels (sRGB, RGBA8) are averaged into cells of `CELL_PT` points. A cell makes a
//! *transition* when its relative luminance has come 0.1 (of the brightest white) or more back from the
//! last extreme it reached, the darker side below 0.8; a saturated red (R / (R+G+B) at least 0.8) is
//! counted again on its own scale, a change of 20 or more in max(0, R−G−B) × 320 (WCAG's red flash).
//! A *view* (10° of the reader's view, `VIEW_PT`: about 320 points on a phone held at 30 cm, or the
//! whole screen when it is smaller; views a quarter of one apart) makes a transition when its mean has
//! turned the other way from its last, by a quarter of a cell's step, and the cells in it that made
//! one that way at the same moment (within `TOGETHER_S`), less those that went the other way, cover a
//! quarter or more of it. A *flash* is a pair of a view's transitions, opposed. So small things may blink as fast as they like, and many small things moving (a flock over a
//! red sky) are not a flash because each cell's change comes at its own moment: only a large area
//! changing together is. Patterns are counted too: when a quarter of a view's cells each flash more
//! than three times a second, each with most of its neighbours (a checkerboard reversing, stripes),
//! whatever the phase of one patch against another. Static, or a flock, whose cells each change on
//! their own, is neither. More than three flashes in any second fails.
//!
//! The check plays a plan at 60 frames a second and hands each frame to [`Meter::frame`]
//! (`<toy>-check flashes`, check_flashes.rs); the meter itself needs no GPU, so its tests are plain.

/// A cell's side, in points.
pub const CELL_PT: f64 = 8.0;
/// 10° of the reader's view on a phone at 30 cm, in points.
pub const VIEW_PT: f64 = 320.0;
/// More flashes than this in any second, over a quarter of the view, fails (WCAG 2.3.1).
pub const LIMIT: f64 = 3.0;
/// Cells' transitions this close together count as one change of the screen's.
pub const TOGETHER_S: f64 = 0.07;

/// The linear value of each sRGB byte.
fn linear() -> [f32; 256] {
    std::array::from_fn(|i| {
        let c = i as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// A cell's measure: its last extreme, and which way it last went.
#[derive(Clone, Default)]
struct Track {
    ext: f32,
    dir: i8,
    started: bool,
    /// The frame of its last transition, and which way (0: none yet).
    turned: (u64, i8),
    /// Its transitions' frames in the last second that its neighbours made with it (`Meter::frame`).
    recent: std::collections::VecDeque<u64>,
}

impl Track {
    /// `v` this frame: a transition when it has come `step` or more back from the last extreme (and,
    /// for luminance, the darker side is under 0.8).
    fn push(&mut self, v: f32, step: f32, dark_below: f32, frame: u64) {
        if !self.started {
            (self.ext, self.started) = (v, true);
            return;
        }
        // further the way it last went: the extreme follows
        if self.dir == 1 && v >= self.ext || self.dir == -1 && v <= self.ext {
            self.ext = v;
            return;
        }
        // back against it (or the first move): a transition once it is a step from the extreme
        if (v - self.ext).abs() >= step && v.min(self.ext) < dark_below {
            self.dir = if v > self.ext { 1 } else { -1 };
            self.ext = v;
            self.turned = (frame, self.dir);
        }
    }
}

/// A view's changes for one measure: which way it last went, and the frames they came in the last second.
#[derive(Clone, Default)]
struct Turns {
    dir: i8,
    at: std::collections::VecDeque<u64>,
}

/// What a frame, or a run, came to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Worst {
    /// The most flashes in a second that a quarter of some view reached (transitions / 2).
    pub per_second: f64,
    /// Whether that was the red flash's count.
    pub red: bool,
    /// When (the meter's seconds), and the view's centre there, in points.
    pub t: f64,
    pub at: [f64; 2],
}

impl Worst {
    pub fn fails(&self) -> bool {
        self.per_second > LIMIT
    }
}

/// A summed-area table of `f` over a `cols`×`rows` grid.
fn table(cols: usize, rows: usize, f: impl Fn(usize) -> f64) -> Vec<f64> {
    let mut sat = vec![0.0; (cols + 1) * (rows + 1)];
    for r in 0..rows {
        for c in 0..cols {
            sat[(r + 1) * (cols + 1) + c + 1] =
                f(r * cols + c) + sat[r * (cols + 1) + c + 1] + sat[(r + 1) * (cols + 1) + c]
                    - sat[r * (cols + 1) + c];
        }
    }
    sat
}

/// The flashes of a screen, frame by frame.
pub struct Meter {
    cols: usize,
    rows: usize,
    cell_px: f64,
    view: (usize, usize),
    fps: f64,
    frame: u64,
    /// Each cell's luminance and red, and each view's mean of them (`views`: their top-left cells).
    lum: Vec<Track>,
    red: Vec<Track>,
    views: Vec<[usize; 2]>,
    view_lum: Vec<Track>,
    view_red: Vec<Track>,
    /// Each view's changes, luminance's and red's.
    turns: [Vec<Turns>; 2],
    lut: [f32; 256],
    /// The worst so far.
    pub worst: Worst,
}

impl Meter {
    /// A screen of `w`×`h` pixels at `ppp` pixels a point, its frames `fps` a second.
    pub fn new(w: u32, h: u32, ppp: f64, fps: f64) -> Meter {
        let cell_px = (CELL_PT * ppp).max(1.0);
        let cols = ((w as f64 / cell_px).ceil() as usize).max(1);
        let rows = ((h as f64 / cell_px).ceil() as usize).max(1);
        let side = ((VIEW_PT / CELL_PT).round() as usize).max(1);
        let view = (side.min(cols), side.min(rows));
        // views a quarter of a view apart, the last against the far edge
        let starts = |n: usize, v: usize| {
            let step = (v / 4).max(1);
            let mut s: Vec<usize> = (0..=n - v).step_by(step).collect();
            if s.last() != Some(&(n - v)) {
                s.push(n - v);
            }
            s
        };
        let views: Vec<[usize; 2]> = starts(rows, view.1)
            .into_iter()
            .flat_map(|r| starts(cols, view.0).into_iter().map(move |c| [c, r]))
            .collect();
        Meter {
            cols,
            rows,
            cell_px,
            view,
            fps,
            frame: 0,
            lum: vec![Track::default(); cols * rows],
            red: vec![Track::default(); cols * rows],
            view_lum: vec![Track::default(); views.len()],
            view_red: vec![Track::default(); views.len()],
            turns: [
                vec![Turns::default(); views.len()],
                vec![Turns::default(); views.len()],
            ],
            views,
            lut: linear(),
            worst: Worst::default(),
        }
    }

    /// The cells' mean linear R, G, B of one frame.
    fn cells(&self, px: &[u8], w: u32, h: u32) -> Vec<[f32; 4]> {
        let mut sum = vec![[0.0f32; 4]; self.cols * self.rows];
        for y in 0..h as usize {
            let r = ((y as f64 / self.cell_px) as usize).min(self.rows - 1);
            for x in 0..w as usize {
                let c = ((x as f64 / self.cell_px) as usize).min(self.cols - 1);
                let p = &px[(y * w as usize + x) * 4..][..3];
                let s = &mut sum[r * self.cols + c];
                s[0] += self.lut[p[0] as usize];
                s[1] += self.lut[p[1] as usize];
                s[2] += self.lut[p[2] as usize];
                s[3] += 1.0;
            }
        }
        for s in &mut sum {
            let n = s[3].max(1.0);
            (s[0], s[1], s[2]) = (s[0] / n, s[1] / n, s[2] / n);
        }
        sum
    }

    /// The sum over the view at `[c, r]` of a table.
    fn over(&self, sat: &[f64], [c, r]: [usize; 2]) -> f64 {
        let (vw, vh, w) = (self.view.0, self.view.1, self.cols + 1);
        sat[(r + vh) * w + c + vw] + sat[r * w + c] - sat[r * w + c + vw] - sat[(r + vh) * w + c]
    }

    /// One frame's pixels (RGBA8, sRGB, rows top down): what this frame came to.
    pub fn frame(&mut self, px: &[u8], w: u32, h: u32) -> Worst {
        let cells = self.cells(px, w, h);
        let mut values = vec![[0.0f32; 2]; cells.len()];
        for (i, [r, g, b, _]) in cells.into_iter().enumerate() {
            let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
            let s = r + g + b;
            let red = if s > 0.0 && r / s >= 0.8 {
                (r - g - b).max(0.0) * 320.0
            } else {
                0.0
            };
            self.lum[i].push(l, 0.1, 0.8, self.frame);
            let window = self.fps.round().max(1.0) as u64;
            let recent = &mut self.lum[i].recent;
            while recent.front().is_some_and(|&f| f + window <= self.frame) {
                recent.pop_front();
            }
            self.red[i].push(red, 20.0, f32::INFINITY, self.frame);
            values[i] = [l, red];
        }
        self.patches();
        // each view's mean must move too, by a quarter of a cell's step: the change is the view's, not
        // only its cells' each their own way
        let n = (self.view.0 * self.view.1) as f64;
        let sat_l = table(self.cols, self.rows, |i| values[i][0] as f64);
        let sat_r = table(self.cols, self.rows, |i| values[i][1] as f64);
        for k in 0..self.views.len() {
            let at = self.views[k];
            let (l, r) = (self.over(&sat_l, at) / n, self.over(&sat_r, at) / n);
            // (the darker side's limit is each cell's: a patch flashing on white leaves the view's mean bright)
            self.view_lum[k].push(l as f32, 0.1 / 4.0, f32::INFINITY, self.frame);
            self.view_red[k].push(r as f32, 20.0 / 4.0, f32::INFINITY, self.frame);
        }
        let t = self.frame as f64 / self.fps;
        let mut now = Worst::default();
        for red in [false, true] {
            if let Some((n, at)) = self.screen(red) {
                if n > now.per_second {
                    now = Worst {
                        per_second: n,
                        red,
                        t,
                        at,
                    };
                }
            }
        }
        if let Some((n, at)) = self.patterns() {
            if n > now.per_second {
                now = Worst {
                    per_second: n,
                    red: false,
                    t,
                    at,
                };
            }
        }
        self.frame += 1;
        if now.per_second > self.worst.per_second {
            self.worst = now;
        }
        now
    }

    /// Each cell that turned this frame along with most of its neighbours (a patch of a pattern, not a
    /// bird passing or a speck of static) keeps the frame among its recent transitions.
    fn patches(&mut self) {
        let (cols, rows, frame) = (self.cols, self.rows, self.frame);
        let mut keep = Vec::new();
        for r in 0..rows {
            for c in 0..cols {
                let t = &self.lum[r * cols + c];
                if t.turned.0 != frame || t.turned.1 == 0 {
                    continue;
                }
                // its eight neighbours, this frame or the last: a patch has most of them with it (5 of 8
                // inside a stripe two cells wide), a thin line sliding through the cells (a drawing
                // zooming) only the two along it, static a few by chance
                let around = (-1i64..=1)
                    .flat_map(|dr| (-1i64..=1).map(move |dc| (dr, dc)))
                    .filter(|&d| d != (0, 0))
                    .filter_map(|(dr, dc)| {
                        let (rr, cc) = (r as i64 + dr, c as i64 + dc);
                        ((0..rows as i64).contains(&rr) && (0..cols as i64).contains(&cc))
                            .then(|| rr as usize * cols + cc as usize)
                    });
                let (mut there, mut with) = (0, 0);
                for j in around {
                    let n = &self.lum[j];
                    there += 1;
                    with += usize::from(n.turned.1 == t.turned.1 && frame - n.turned.0 <= 1);
                }
                if with * 8 >= there * 5 {
                    keep.push(r * cols + c);
                }
            }
        }
        for i in keep {
            self.lum[i].recent.push_back(frame);
        }
    }

    /// Patterns: the most flashes in the last second that each of a quarter of some view's cells made
    /// on its own (a checkerboard or stripes reversing, cells flickering at their own phases), and
    /// where. A flock's birds pass a cell now and then, not several times a second.
    fn patterns(&self) -> Option<(f64, [f64; 2])> {
        let top = self.lum.iter().map(|t| t.recent.len()).max().unwrap_or(0);
        let need = (self.view.0 * self.view.1).div_ceil(4) as f64;
        // from the most down: the first count a quarter of some view's cells reach (a flash: two)
        for k in (2..=top).rev() {
            let sat = table(self.cols, self.rows, |i| {
                f64::from(u8::from(self.lum[i].recent.len() >= k))
            });
            if let Some(&[c, r]) = self.views.iter().find(|&&v| self.over(&sat, v) >= need) {
                let at = [
                    (c as f64 + self.view.0 as f64 / 2.0) * CELL_PT,
                    (r as f64 + self.view.1 as f64 / 2.0) * CELL_PT,
                ];
                return Some(((k / 2) as f64, at));
            }
        }
        None
    }

    /// The most flashes in the last second of any view for one measure, after this frame, and where.
    /// A view changes when its mean turns this frame and the cells that went that way lately, less
    /// those that went the other way (a flock's many small things twinkle both ways at once: no net
    /// change), cover a quarter of it.
    fn screen(&mut self, red: bool) -> Option<(f64, [f64; 2])> {
        let window = self.fps.round().max(1.0) as u64;
        let together = (self.fps * TOGETHER_S).ceil().max(1.0) as u64;
        let frame = self.frame;
        let (cells, views) = if red {
            (&self.red, &self.view_red)
        } else {
            (&self.lum, &self.view_lum)
        };
        let lately = |t: &Track, dir: i8| t.turned.1 == dir && frame - t.turned.0 < together;
        let need = (self.view.0 * self.view.1).div_ceil(4) as f64;
        let mut nets: [Option<Vec<f64>>; 2] = [None, None];
        let mut turned = Vec::new();
        let last = &self.turns[usize::from(red)];
        for (k, v) in views.iter().enumerate() {
            // the view's mean went a new way lately (it may lead its cells by a frame or two)
            let dir = v.turned.1;
            if !lately(v, dir) || dir == last[k].dir {
                continue;
            }
            let net = nets[usize::from(dir > 0)].get_or_insert_with(|| {
                table(self.cols, self.rows, |i| {
                    f64::from(i8::from(lately(&cells[i], dir)) - i8::from(lately(&cells[i], -dir)))
                })
            });
            let n = self.over(net, self.views[k]);
            if n >= need {
                turned.push((k, dir));
                if std::env::var_os("KIT_FLASHES_SAY").is_some() {
                    // (each view's changes, to see what a failing plan counted)
                    let [c, r] = self.views[k];
                    eprintln!(
                        "flashes: frame {frame} {} {}, view at cell {c},{r}: its mean {:.3}, cells net {n:.0} of {need:.0}",
                        if red { "red" } else { "luminance" },
                        if dir > 0 { "up" } else { "down" },
                        v.ext,
                    );
                }
            }
        }
        let turns = &mut self.turns[usize::from(red)];
        for (k, dir) in turned {
            turns[k].at.push_back(frame);
            turns[k].dir = dir;
        }
        let mut best: Option<(f64, [f64; 2])> = None;
        for (k, tk) in turns.iter_mut().enumerate() {
            while tk.at.front().is_some_and(|&f| f + window <= frame) {
                tk.at.pop_front();
            }
            let n = tk.at.len() as f64 / 2.0;
            if n > best.map_or(0.0, |b| b.0) {
                let [c, r] = self.views[k];
                let at = [
                    (c as f64 + self.view.0 as f64 / 2.0) * CELL_PT,
                    (r as f64 + self.view.1 as f64 / 2.0) * CELL_PT,
                ];
                best = Some((n, at));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, rgb: [u8; 3]) -> Vec<u8> {
        (0..w * h)
            .flat_map(|_| [rgb[0], rgb[1], rgb[2], 255])
            .collect()
    }

    /// A screen of `w`×`h` points (ppp 1) whose left `part` of its width is `on` in the frames
    /// `on_at` says, black otherwise, at 60 frames a second for `secs`.
    fn play(
        w: u32,
        h: u32,
        part: f64,
        on: [u8; 3],
        secs: f64,
        on_at: impl Fn(u64) -> bool,
    ) -> Worst {
        let mut m = Meter::new(w, h, 1.0, 60.0);
        let edge = (w as f64 * part) as u32;
        for f in 0..(secs * 60.0) as u64 {
            let mut px = solid(w, h, [0, 0, 0]);
            if on_at(f) {
                for y in 0..h {
                    for x in 0..edge {
                        let i = ((y * w + x) * 4) as usize;
                        px[i..i + 3].copy_from_slice(&on);
                    }
                }
            }
            m.frame(&px, w, h);
        }
        m.worst
    }

    #[test]
    fn a_whole_screen_strobing_ten_times_a_second_fails() {
        let w = play(390, 844, 1.0, [255, 255, 255], 2.0, |f| {
            (f / 3).is_multiple_of(2)
        });
        assert!(w.fails(), "{w:?}");
        assert!((w.per_second - 10.0).abs() <= 1.0, "{w:?}");
        assert!(!w.red);
    }

    #[test]
    fn two_flashes_a_second_pass() {
        // on for 5 frames every 30: two flashes a second
        let w = play(390, 844, 1.0, [255, 255, 255], 3.0, |f| f % 30 < 5);
        assert!(!w.fails(), "{w:?}");
        assert!((w.per_second - 2.0).abs() <= 0.5, "{w:?}");
    }

    #[test]
    fn four_flashes_a_second_fail() {
        let w = play(390, 844, 1.0, [255, 255, 255], 3.0, |f| f % 15 < 4);
        assert!(w.fails(), "{w:?}");
    }

    #[test]
    fn a_third_of_the_view_strobing_fails() {
        let w = play(320, 320, 0.3, [255, 255, 255], 2.0, |f| {
            (f / 3).is_multiple_of(2)
        });
        assert!(w.fails(), "{w:?}");
    }

    #[test]
    fn a_soft_flicker_five_times_a_second_fails() {
        // no hard edges: black to white and back in 12 frames, eased
        let mut m = Meter::new(390, 844, 1.0, 60.0);
        for f in 0..120u64 {
            let u = (f % 12) as f64 / 12.0;
            let v = ((0.5 - 0.5 * (u * std::f64::consts::TAU).cos()) * 255.0) as u8;
            m.frame(&solid(390, 844, [v, v, v]), 390, 844);
        }
        assert!(m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn a_checkerboard_reversing_fails() {
        // squares of 40 points, black and white trading places ten times a second
        let (w, h) = (390u32, 844u32);
        let mut m = Meter::new(w, h, 1.0, 60.0);
        for f in 0..120u64 {
            let flip = (f / 3) % 2;
            let px: Vec<u8> = (0..w * h)
                .flat_map(|i| {
                    let (x, y) = (i % w / 40, i / w / 40);
                    let v = if (u64::from(x + y) + flip).is_multiple_of(2) {
                        255
                    } else {
                        0
                    };
                    [v, v, v, 255]
                })
                .collect();
            m.frame(&px, w, h);
        }
        assert!(m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn stripes_reversing_fail() {
        // stripes 16 points wide, black and white trading places eight times a second
        let (w, h) = (390u32, 844u32);
        let mut m = Meter::new(w, h, 1.0, 60.0);
        for f in 0..120u64 {
            let flip = (f / 4) % 2;
            let px: Vec<u8> = (0..w * h)
                .flat_map(|i| {
                    let v = if (u64::from(i % w / 16) + flip).is_multiple_of(2) {
                        255
                    } else {
                        0
                    };
                    [v, v, v, 255]
                })
                .collect();
            m.frame(&px, w, h);
        }
        assert!(m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn a_line_drawing_sliding_is_not_a_flash() {
        // Pando's dive: thin dark lines on cream, 12 points apart, sliding 3 points a frame at half a
        // pixel a point, so each cell darkens and clears several times a second
        let (w, h) = (196u32, 422u32);
        let mut m = Meter::new(w, h, 0.5, 60.0);
        for f in 0..120u32 {
            let px: Vec<u8> = (0..w * h)
                .flat_map(|i| {
                    let (x, y) = (i % w, i / w);
                    let line = (x + f * 3 / 2) % 6 == 0 || (y + f) % 9 == 0;
                    let v = if line { 90 } else { 245 };
                    [v, v, v - 10, 255]
                })
                .collect();
            m.frame(&px, w, h);
        }
        assert!(!m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn a_patch_flashing_on_white_fails() {
        // 40% of a white screen between white and a grey of luminance 0.6, ten times a second
        let mut m = Meter::new(320, 320, 1.0, 60.0);
        for f in 0..120u64 {
            let mut px = solid(320, 320, [255, 255, 255]);
            if (f / 3).is_multiple_of(2) {
                for y in 0..320u32 {
                    for x in 0..128u32 {
                        let i = ((y * 320 + x) * 4) as usize;
                        px[i..i + 3].copy_from_slice(&[203, 203, 203]);
                    }
                }
            }
            m.frame(&px, 320, 320);
        }
        assert!(m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn a_small_blinking_light_may_blink_fast() {
        // a tenth of the width, strobing at 10 Hz: under a quarter of any view
        let w = play(390, 844, 0.1, [255, 255, 255], 2.0, |f| {
            (f / 3).is_multiple_of(2)
        });
        assert!(!w.fails(), "{w:?}");
    }

    #[test]
    fn a_dim_flicker_is_not_a_flash() {
        // grey 40 against black: under 0.1 of the brightest white in luminance
        let w = play(390, 844, 1.0, [40, 40, 40], 2.0, |f| {
            (f / 3).is_multiple_of(2)
        });
        assert_eq!(w.per_second, 0.0, "{w:?}");
    }

    #[test]
    fn bright_changes_above_the_dark_limit_are_not_flashes() {
        // between two bright greys, both over 0.8 in luminance: not a flash however fast
        let mut m = Meter::new(390, 844, 1.0, 60.0);
        for f in 0..120u64 {
            let v = if (f / 3).is_multiple_of(2) { 255 } else { 235 };
            m.frame(&solid(390, 844, [v, v, v]), 390, 844);
        }
        assert_eq!(m.worst.per_second, 0.0);
    }

    #[test]
    fn a_saturated_red_flash_is_counted_as_red() {
        // a deep red against black: under the luminance step at a dim red, over the red one
        let w = play(390, 844, 1.0, [110, 0, 0], 2.0, |f| {
            (f / 3).is_multiple_of(2)
        });
        assert!(w.fails() && w.red, "{w:?}");
    }

    #[test]
    fn a_dense_twinkle_is_not_a_flash() {
        // every cell flips between black and white at its own phase, every few frames, like static: the
        // screen as a whole never brightens or darkens, and no patch of it flashes together
        let (w, h) = (320u32, 320u32);
        let mut m = Meter::new(w, h, 1.0, 60.0);
        for f in 0..120u64 {
            let mut px = solid(w, h, [0, 0, 0]);
            for y in 0..h {
                for x in 0..w {
                    let cell = (x / 8 * 7919 + y / 8 * 104_729) as u64;
                    if ((f + cell) / 3).is_multiple_of(2) {
                        let i = ((y * w + x) * 4) as usize;
                        px[i..i + 3].copy_from_slice(&[255, 255, 255]);
                    }
                }
            }
            m.frame(&px, w, h);
        }
        assert!(!m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn many_small_things_moving_over_red_are_not_a_flash() {
        // a red sky (as Murmuration's sunset) crossed by hundreds of dark birds, each 6 points, moving
        // 3 points a frame: every cell darkens and clears often, but never a quarter of the view at once
        let (w, h) = (390u32, 844u32);
        let mut m = Meter::new(w, h, 1.0, 60.0);
        let birds: Vec<[f64; 3]> = (0..600)
            .map(|i| {
                let k = i as f64;
                [
                    (k * 97.3) % w as f64,
                    (k * 211.7) % h as f64,
                    1.0 + (k * 0.37) % 3.0,
                ]
            })
            .collect();
        for f in 0..180 {
            let mut px = solid(w, h, [220, 20, 10]);
            for b in &birds {
                let x0 = ((b[0] + b[2] * f as f64) % w as f64) as u32;
                let y0 = ((b[1] + 0.5 * b[2] * f as f64) % h as f64) as u32;
                for y in y0..(y0 + 6).min(h) {
                    for x in x0..(x0 + 6).min(w) {
                        let i = ((y * w + x) * 4) as usize;
                        px[i..i + 3].copy_from_slice(&[10, 10, 30]);
                    }
                }
            }
            m.frame(&px, w, h);
        }
        assert!(!m.worst.fails(), "{:?}", m.worst);
    }

    #[test]
    fn a_slow_fade_is_one_transition_each_way() {
        // black to white and back over a second each: one flash, however many frames it takes
        let w = play(390, 844, 1.0, [255, 255, 255], 4.0, |f| f % 120 < 60);
        assert!(w.per_second <= 1.0, "{w:?}");
        let mut m = Meter::new(100, 100, 1.0, 60.0);
        for f in 0..240u64 {
            let u = (f % 120) as f64 / 60.0;
            let v = ((if u < 1.0 { u } else { 2.0 - u }) * 255.0) as u8;
            m.frame(&solid(100, 100, [v, v, v]), 100, 100);
        }
        assert!(m.worst.per_second <= 1.0, "{:?}", m.worst);
    }

    #[test]
    fn a_tiny_screen_is_its_own_view() {
        let w = play(40, 30, 1.0, [255, 255, 255], 2.0, |f| {
            (f / 3).is_multiple_of(2)
        });
        assert!(w.fails(), "{w:?}");
    }
}
