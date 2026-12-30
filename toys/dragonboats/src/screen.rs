//! What the big screen (or a device alone) shows: the banks, both boats and their crews, the splashes, the
//! finish and the course along the foot, the winners' banner and the firecrackers; upright alone, the red
//! boat's drum below the race for the reader to tap. And the cut sheet, every piece laid out large.

use crate::course::{self, More};
use crate::figures::{self, Cuts};
use crate::hide::{self, Look, Table};
use crate::marks::Flags;
use crate::race::{self, drive_time, Phase, Race};
use crate::scene::{self, Crew, View, RED, YELLOW};
use std::f32::consts::PI;

/// Every cut piece the pictures are laid from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pieces {
    pub cuts: Cuts,
    pub flags: Flags,
    pub more: More,
}

/// What the screen's picture depends on now.
pub struct Now<'a> {
    pub race: &'a Race,
    pub t: f64,
    pub cam: f64,
    pub cheer: f32,
    /// the room's paddlers' marks (seat, mark) and their boats
    pub marks: &'a [(u8, u8, usize)],
    /// whether the reader drums (alone, or a screen no phone has joined): the drum is drawn to tap
    pub drums: bool,
}

/// The view for a size and the camera.
pub fn view(size: [u32; 2], cam: f64) -> View {
    View::new(size[0] as f32, size[1] as f32, cam as f32)
}

pub fn lay(t: &mut Table, p: &Pieces, size: [u32; 2], n: &Now) {
    let v = view(size, n.cam);
    t.begin(v.w, v.h, v.s * 0.05);
    let c = &p.cuts;
    let winner = match n.race.phase {
        Phase::Done { since, winner } => Some((winner, (n.t - since) as f32)),
        _ => None,
    };
    // the clouds are taken off as the winners' banner comes down into the sky (`course::banner`)
    let clear = winner.map_or(0.0, |(_, s)| ((s - 0.5) / 0.9).clamp(0.0, 1.0));
    scene::banks(t, c, &v, n.t, n.cheer, clear);
    // the banner hangs on the far bank's set piece, so it is laid before the boats
    if let Some((w, _)) = winner {
        let won: Vec<u8> = n.marks.iter().filter(|m| m.2 == w).map(|m| m.1).collect();
        course::banner(t, c, &p.flags, &v, n.race, &won, n.t);
    }
    let seats: Vec<(u8, u8)> = n.marks.iter().map(|m| (m.0, m.1)).collect();
    course::finish(t, &p.more, &v, n.race, n.t);
    for i in 0..2 {
        let b = &n.race.boats[i];
        let crew = Crew {
            c,
            f: &p.flags,
            marks: &seats,
            now: n.t,
            period: b.drum.interval,
            drive: drive_time(b.drum.rate()),
            standard: p.more.standard,
            halo: p.more.disc,
        };
        // the winners' dragon rears its head; the leader's lifts a little as it draws ahead
        let (lead, gap) = n.race.lead();
        let leads = b.x >= lead - 1e-6 && gap > 1.0;
        let rear = match winner {
            Some((w, s)) if w == i => (s * 2.0).min(1.0) * (1.0 + 0.3 * (s * 6.0).sin()),
            _ if leads && winner.is_none() => (gap as f32 / 10.0).min(0.35),
            _ => 0.0,
        };
        // the far boat held a little back from the gauze
        let back = if i == 0 { 0.25 } else { 0.0 };
        scene::boat(t, &crew, &v, b, i, back, rear);
        scene::water(t, c, &v, i, n.t);
        scene::splashes(t, &crew, p.more.spray, &v, b, i);
    }
    course::strip(t, c, &p.more, &v, n.race);
    course::crackers(t, c, &v, n.race, n.t);
    if n.drums && v.h > v.w {
        drum(t, p, &v, n.race, n.t);
    }
}

/// Upright alone: the red boat's drum, large below the race, struck by the reader's taps (and by its
/// drummer's when the reader stops).
fn drum(t: &mut Table, p: &Pieces, v: &View, race: &Race, now: f64) {
    let [x, y, r] = v.drum;
    let r = r * 0.85;
    let since = (now - race.boats[0].struck) as f32;
    let swell = 1.0 + 0.07 * (1.0 - since / 0.14).max(0.0);
    // seen end on, as on a phone round the screen: its shell, coins cut round it, the pale head inside
    course::drum_face(t, &p.more, [x, y], r * swell, RED);
    // the two sticks over it, the right one striking
    let lift = (since * 2.2).clamp(0.0, 0.9);
    let stick = Look::new(YELLOW).rim(0.006);
    let c = &p.cuts;
    t.lay(
        c.stick,
        [x + r * 1.05, y - r * 0.9],
        PI * 1.22 - lift * 0.55,
        r * 2.0,
        &stick,
    );
    t.lay(
        c.stick,
        [x - r * 1.05, y - r * 0.9],
        -PI * 0.23 + 0.5,
        r * 2.0,
        &stick,
    );
}

/// Every piece laid out large, and a paddler in eight poses through his stroke, to look at the cuts
/// (`DRAGONBOATS_SHEET=1` with any plan: tools/toys/dragonboats/README.md).
pub fn sheet(t: &mut Table, p: &Pieces, size: [u32; 2]) {
    let (w, h) = (size[0] as f32, size[1] as f32);
    t.begin(w, h, 4.0);
    let c = p.cuts;
    let s = h / 9.0;
    let look = hide::Look::new(scene::YELLOW).rim(0.03);
    let pieces = [
        c.head,
        c.mane,
        c.tail,
        c.torso,
        c.face,
        c.paddle,
        c.drum,
        c.steerer,
        c.flag,
        c.willow,
        c.strand,
        c.temple,
        c.parasol,
        p.flags.flag[3],
    ];
    for (k, piece) in pieces.iter().enumerate() {
        let x = (k % 7) as f32 * w / 7.0 + w / 14.0;
        let y = if k < 7 { h * 0.3 } else { h * 0.62 };
        t.lay(*piece, [x, y], 0.0, s, &look);
    }
    for k in 0..8 {
        let b = race::Bench {
            caught: 0.0,
            len: 1.0,
            quality: 1.0,
            ..race::Bench::default()
        };
        let pose = scene::pose(&b, k as f64 * 0.833 / 8.0, 0.833, 0.416);
        let x = (k as f32 + 0.5) * w / 8.0;
        let hull = hide::Look::new(scene::RED).rim(0.03);
        t.lay(c.hull, [x, h * 0.92], 0.0, s * 0.5, &hull);
        let d = scene::dress(0, if k % 2 == 0 { Some(k as u8) } else { None }, 0.0);
        scene::paddler(t, &c, &p.flags, [x, h * 0.9], s * 0.8, pose, &d);
    }
    let _ = figures::HULL;
}
