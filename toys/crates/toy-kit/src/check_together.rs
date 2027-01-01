//! A plan's friend on a second phone (`Toy::together`): the plan's `"friend"` is a plan of its own (its
//! events, shots and film; its size the plan's), played at the same time by a second host of the same toy,
//! the two linked through the relay in memory (`together::relay`), each word `"lag"` seconds on its way
//! (default 0.08). Its shots and film go in `<out>/friend/`. Events on either side:
//!
//! ```json
//! { "t": 0.5, "together": "start" }   // "Play together": a new room
//! { "t": 1.0, "together": "join" }    // the friend joins the room the other phone is in (its code)
//! { "t": 6.0, "together": "drop" }    // this phone's line drops (it tries again by itself)
//! { "t": 9.0, "together": "leave" }   // "Leave"
//! ```
//!
//! A plan with a friend isn't touch-checked: a touch's shadow would play without the friend.

use super::*;
use crate::chrome::{In, Out};
use crate::together::{relay::Relay, Ask};

pub(super) struct Pair<T: Toy> {
    friend: Run<T>,
    plan: Plan,
    relay: Relay,
    target: Offscreen,
    out: PathBuf,
    size: [u32; 2],
    ppp: f64,
    shots: Vec<(f64, String)>,
    film_next: Option<f64>,
    film_i: usize,
}

impl<T: Toy> Pair<T> {
    pub(super) fn new(
        gpu: &Gpu,
        name: &str,
        plan: &Plan,
        out: &Path,
        [w, h]: [u32; 2],
        ppp: f64,
    ) -> anyhow::Result<Option<Pair<T>>> {
        let Some(fp) = plan.friend.as_deref() else {
            return Ok(None);
        };
        // (the friend's plan, read as a plan again: Plan holds no Clone)
        let mut fplan = Plan {
            events: fp.events.clone(),
            shots: fp
                .shots
                .iter()
                .map(|s| match s {
                    Shot::At(t) => Shot::At(*t),
                    Shot::Named { t, name } => Shot::Named {
                        t: *t,
                        name: name.clone(),
                    },
                })
                .collect(),
            film: fp.film.as_ref().map(|f| Film {
                from: f.from,
                to: f.to,
                every: f.every,
                fingers: f.fingers,
            }),
            restore: fp.restore.clone(),
            ..Plan::default()
        };
        fplan.night = plan.night;
        fplan.reduce_motion = plan.reduce_motion;
        fplan.native_chrome = plan.native_chrome;
        let friend = Run::<T>::new(
            gpu.clone(),
            name,
            &fplan,
            w,
            h,
            ppp,
            schedule(&fplan.events),
        )?;
        let mut shots: Vec<(f64, String)> = fplan
            .shots
            .iter()
            .map(|s| match s {
                Shot::At(t) => (*t, format!("{t:06.2}")),
                Shot::Named { t, name } => (*t, name.clone()),
            })
            .collect();
        shots.sort_by(|a, b| a.0.total_cmp(&b.0));
        let out = out.join("friend");
        std::fs::create_dir_all(&out)?;
        Ok(Some(Pair {
            friend,
            film_next: fplan.film.as_ref().map(|f| f.from),
            plan: fplan,
            relay: Relay::new(plan.lag.unwrap_or(0.08)),
            target: Offscreen::new(gpu, w, h),
            out,
            size: [w, h],
            ppp,
            shots,
            film_i: 0,
        }))
    }
}

/// Before the phones' updates at `t`: the friend's events, both plans' `together` events, and what the
/// relay delivers by now.
pub(super) fn step<T: Toy>(
    pair: &mut Option<Pair<T>>,
    run: &mut Run<T>,
    t: f64,
) -> anyhow::Result<()> {
    let Some(p) = pair else {
        run.asks.clear();
        return Ok(());
    };
    p.friend.dispatch(&p.plan.events, t)?;
    for phone in 0..2 {
        let asks = std::mem::take(if phone == 0 {
            &mut run.asks
        } else {
            &mut p.friend.asks
        });
        for a in asks {
            let other = if phone == 0 { &p.friend } else { &*run };
            let ask = match a.as_str() {
                "start" => Ask::Start,
                "leave" => Ask::Leave,
                "join" => match other.host.ctx.together.code() {
                    Some(c) => Ask::Join(c.to_string()),
                    None => anyhow::bail!(
                        "together \"join\" at t={t:.2}: the other phone is in no room (\"start\" first)"
                    ),
                },
                "drop" => {
                    p.relay.drop_phone(phone, t);
                    continue;
                }
                other => anyhow::bail!("together {other:?} at t={t:.2}: start, join, leave or drop"),
            };
            let host = if phone == 0 {
                &mut run.host
            } else {
                &mut p.friend.host
            };
            host.send(In::Together(ask));
        }
    }
    for (phone, a) in p.relay.due(t) {
        let host = if phone == 0 {
            &mut run.host
        } else {
            &mut p.friend.host
        };
        host.send(In::Together(a));
    }
    p.friend.host.update(t);
    Ok(())
}

/// After the updates: each phone's socket ops to the relay, and the friend's shots and film.
pub(super) fn events<T: Toy>(
    pair: &mut Option<Pair<T>>,
    host: &mut Host<T>,
    t: f64,
    log: &mut dyn Write,
) -> anyhow::Result<()> {
    let ours = host.take_events();
    let Some(p) = pair else {
        return Ok(());
    };
    let theirs = p.friend.host.take_events();
    for (phone, evs) in [(0, ours), (1, theirs)] {
        for e in evs {
            if let Out::Together { together } = e {
                p.relay.op(phone, together, t);
            }
        }
    }
    let shot_now = p.shots.first().is_some_and(|s| s.0 <= t + 1e-9);
    let film_end = p.plan.film.as_ref().map(|f| f.to).unwrap_or(0.0);
    let film_now = matches!(p.film_next, Some(n) if n <= t + 1e-9 && t <= film_end + 1e-9);
    if !(shot_now || film_now) {
        return Ok(());
    }
    let [w, h] = p.size;
    let fh = &mut p.friend.host;
    fh.draw(&p.target.view);
    let px = p.target.read(&fh.ctx.gpu);
    while p.shots.first().is_some_and(|s| s.0 <= t + 1e-9) {
        let (_, name) = p.shots.remove(0);
        let path = p.out.join(format!("{name}.png"));
        write_png(&path, w, h, &px)?;
        crate::shell_json(fh, &p.out.join(format!("{name}.shell.json")), [w, h], p.ppp)?;
        writeln!(log, "friend's shot {t:>7.2}s {}", path.display())?;
    }
    if film_now {
        let mut px = px;
        let film = p.plan.film.as_ref().unwrap();
        if film.fingers {
            draw_fingers(
                &mut px,
                w,
                h,
                p.ppp,
                &fingers_at(&pointers(&p.plan.events), t),
            );
        }
        write_png(
            &p.out.join("film").join(format!("{:04}.png", p.film_i)),
            w,
            h,
            &px,
        )?;
        p.film_i += 1;
        p.film_next = p.film_next.map(|n| n + film.every);
    }
    Ok(())
}

/// The touches to check (none unless asked for; none with a friend, whose answers a touch's shadow, played
/// without the friend, would lack).
pub(super) fn touch_checks(
    plan: &Plan,
    opts: &Options,
    fps: f64,
    frames: usize,
    paired: bool,
) -> Vec<Touch> {
    let asked = opts.tap_check || opts.strict_taps || plan.strict_taps;
    if asked && !paired {
        touches(&plan.events, fps, frames)
    } else {
        Vec::new()
    }
}
