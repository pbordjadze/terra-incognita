//! The table set for one frame, back to front (stage.rs holds the objects, camera.rs photographs them).
//!
//! While the ant is out, only the hole and its last few steps are on the salt: the guesses kept round the
//! nest are put away once it has left (they would give the nest away). When the run is over, the
//! experimenters' board is laid out round the hole: rings scratched in the crust at 1, 2, 4, 8 and 16 m, a
//! red thread from the hole to where the pencil's line ended (how far off it was), the guess circled when
//! it came as near as the ant's own vector, and every guess so far with its player's sign.

use crate::board;
use crate::round::{Round, Stage, RINGS};
use crate::stage::{self, AntPose, AntSet, View};

/// The ant's model, metres long (the real ant is about a centimetre: SOURCES.md).
pub const ANT: f64 = 0.5;
/// The pencil's length, points.
const PENCIL: f32 = 150.0;
/// How long the board takes to lay out after the judging, seconds: the rings, then the thread, then the
/// circle.
const RINGS_IN: f64 = 0.8;
const THREAD_IN: f64 = 0.5;

fn after(r: &Round) -> bool {
    matches!(
        r.stage,
        Stage::Run | Stage::Search | Stage::Home | Stage::Rest
    )
}

/// How much of the kept guesses shows: all once the run has ended and as the next ant comes out, put
/// away as it walks off.
fn marks_shown(r: &Round) -> f32 {
    match r.stage {
        Stage::Emerge => 1.0,
        Stage::Out => (1.0 - r.age as f32 / 0.8).max(0.0),
        Stage::Find | Stage::Aim => 0.0,
        _ => 1.0,
    }
}

/// The rings the board needs: enough for this round's guess and those kept, three at the least.
fn rings_needed(r: &Round) -> usize {
    let mut far = crate::round::len(r.line_end());
    for (_, m) in r.kept() {
        far = far.max(crate::round::len(m.at));
    }
    let n = RINGS
        .iter()
        .position(|q| far <= *q)
        .unwrap_or(RINGS.len() - 1)
        + 1;
    n.clamp(3, RINGS.len())
}

pub fn set_table(p: &mut toy_kit::paint::Painter, v: &View, r: &Round, ant: &AntSet) {
    stage::nest(p, v);
    let judged = r.judged.filter(|_| after(r));
    if let Some(j) = judged {
        let n = rings_needed(r);
        for (i, rad) in RINGS.iter().take(n).enumerate() {
            let k = ((j - i as f64 * 0.12) / RINGS_IN).clamp(0.0, 1.0) as f32;
            stage::scratched_ring(p, v, *rad, k, i as u32);
            board::ring_label(p, v, *rad, i == 0, ((k - 0.6) / 0.4).clamp(0.0, 1.0));
        }
    }
    let shown = marks_shown(r);
    if after(r) {
        // the way out, traced whole once the ant has set off home
        stage::trace(p, v, &r.trace, true, 1.0);
        let end = if r.stage == Stage::Run {
            r.ant.p
        } else {
            r.est
        };
        stage::trace(p, v, &[r.pickup, end], true, 1.0);
        stage::trace(p, v, &r.search_path, true, 0.8);
        stage::pencil_line(p, v, r.pickup, r.line_end(), r.rounds as u32);
    } else {
        // on the way out only its last steps are seen: the rest is the reader's to remember
        let n = r.trace.len();
        stage::trace(p, v, &r.trace[n.saturating_sub(14)..], true, 1.0);
    }
    if shown > 0.0 {
        kept(p, v, r, shown, judged.is_some());
    }
    if let Some(j) = judged {
        let k = ((j - 0.35) / THREAD_IN).clamp(0.0, 1.0) as f32;
        stage::thread(p, v, [0.0, 0.0], r.line_end(), k, r.rounds as u32);
        let sign = if r.ghost {
            None
        } else {
            Some(r.player_of_round())
        };
        let big = 16.0 * v.pt;
        let (c, moved) = board::beside(v, r.line_end(), big * 2.0);
        if moved {
            board::tick(p, v, c, v.px(r.line_end()), 1.0);
        }
        match sign {
            Some(k) => stage::sign(p, k, c, big, [0.1, 0.1, 0.11, 0.95]),
            None => p.disc(c, 2.0 * v.pt, 0.7, [0.15, 0.15, 0.16, 0.8]),
        }
        if r.verdict.1 {
            let k = ((j - 0.9) / 0.6).clamp(0.0, 1.0) as f32;
            stage::circled(p, c, big * 0.95, k, v.pt, r.rounds as u32);
        }
    }
    if shown > 0.0 {
        flag(p, v, r, shown, judged);
    }
    if let Some(q) = r.prey {
        stage::fly(p, v, v.px(q), 0.7, (ANT * v.scale) as f32 * 0.62);
    }
    let (j, jr) = v.jig(1);
    let len = ((ANT * v.scale) as f32).max(11.0 * v.pt);
    let c = v.px(ant.p);
    // a model's legs are set in one of a few poses, not in between
    let stride = (ant.stride * 2.0).round() as f32 * 0.5;
    stage::ant(
        p,
        v,
        &AntPose {
            c: [c[0] + j[0], c[1] + j[1]],
            dir: ant.dir as f32 + jr,
            len,
            stride,
            up: ant.up as f32,
            carrying: ant.carrying,
        },
    );
    pencil(p, v, r, ant, len);
}

/// The guesses kept, each with its player's sign (newer darker), and the dot where that round's ant
/// thought the nest was. This round's own is drawn larger once judged.
fn kept(p: &mut toy_kit::paint::Painter, v: &View, r: &Round, shown: f32, judged: bool) {
    let own = after(r) && !r.ghost && r.stage != Stage::Run;
    for (age, m) in r.kept() {
        let ink = shown * (0.9 - 0.05 * age as f32).max(0.35);
        let c = v.px(m.ant);
        p.disc(c, 1.3 * v.pt, 0.7, [0.1, 0.1, 0.1, 0.6 * ink]);
        if age == 0 && own && judged {
            continue;
        }
        let (c, moved) = board::beside(v, m.at, 16.0 * v.pt);
        if moved {
            board::tick(p, v, c, v.px(m.at), ink);
        }
        stage::sign(p, m.who, c, 10.0 * v.pt, [0.2, 0.2, 0.21, ink]);
        if m.good {
            stage::circled(p, c, 9.0 * v.pt, 1.0, v.pt, age as u32 + 3);
        }
    }
    if after(r) && r.stage != Stage::Run {
        p.disc(v.px(r.est), 1.6 * v.pt, 0.7, [0.08, 0.08, 0.08, 0.75]);
    }
}

/// The paper flag by the nearest guess on the board: it stays with the holder through the next run and
/// moves, pushed in afresh, only once a nearer guess is judged.
fn flag(p: &mut toy_kit::paint::Painter, v: &View, r: &Round, shown: f32, judged: Option<f64>) {
    // this round's guess is in the running only once its thread is laid
    let fresh = after(r) && !r.ghost && r.stage != Stage::Run;
    let pending = fresh && judged.is_none_or(|j| j < 1.3);
    let Some(age) = r.best(pending) else {
        return;
    };
    let Some((_, m)) = r.kept().nth(age) else {
        return;
    };
    let own = fresh && age == 0;
    let room = if own { 16.0 * 2.0 } else { 16.0 } * v.pt;
    let (c, _) = board::beside(v, m.at, room);
    let k = match judged {
        Some(j) if own && r.took_flag => ((j - 1.3) / 0.5).clamp(0.0, 1.0) as f32,
        _ => 1.0,
    };
    let foot = [c[0] + room * 0.55, c[1] + room * 0.2];
    board::flag(p, v, foot, 40.0 * v.pt, k * shown.min(1.0), r.marked as u32);
}

fn pencil(p: &mut toy_kit::paint::Painter, v: &View, r: &Round, ant: &AntSet, ant_len: f32) {
    let (j, jr) = v.jig(2);
    let dir = r.aim as f32 + jr * 0.5;
    let f = [dir.cos(), dir.sin()];
    let len = PENCIL * v.pt;
    let who = Some(r.player);
    match r.stage {
        // set down by the ant once someone points, and waiting by it when the food is found
        Stage::Emerge | Stage::Out | Stage::Find | Stage::Aim
            if r.touched || r.ghost || r.stage == Stage::Aim =>
        {
            let a = v.px(ant.p);
            let d = len + ant_len * 0.7;
            let tip = [a[0] + f[0] * d + j[0], a[1] + f[1] * d + j[1]];
            // the way it points, ruled faintly on ahead: where its line will go
            stage::guide(p, v, tip, f, 90.0 * v.pt);
            stage::pencil(p, v, tip, dir, len, 0.6, who);
        }
        Stage::Run => {
            // (once its line is drawn the hand takes it off the table, out of the board's way)
            let e = v.px(r.line_end());
            stage::pencil(p, v, [e[0] + j[0], e[1] + j[1]], dir, len, 0.25, who);
        }
        _ => {}
    }
}
