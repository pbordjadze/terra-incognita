//! A plan's other phones (`Toy::together`): its `"friend"`, a second phone, and its `"pads"`, phones round a
//! big screen (`Together::room`). Each is a plan of its own (its events, shots and film; a friend's size the
//! plan's, a pad's its own or a phone's), played at the same time by another host of the same toy, all linked
//! through the relay in memory (`together::relay`), each word `"lag"` seconds on its way (default 0.08). Their
//! shots and films go in `<out>/friend/` and `<out>/pad1/`, `<out>/pad2/`, ... Events on any phone:
//!
//! ```json
//! { "t": 0.5, "together": "start" }   // "Play together" (round a big screen: "Show it on this screen")
//! { "t": 1.0, "together": "join" }    // join the room the plan's own phone is in (its code); the plan's own
//!                                     // phone joins its friend's
//! { "t": 6.0, "together": "drop" }    // this phone's line drops (it tries again by itself)
//! { "t": 9.0, "together": "leave" }   // "Leave"
//! ```
//!
//! A plan with other phones isn't touch-checked: a touch's shadow would play without them.

use super::*;
use crate::chrome::{In, Out};
use crate::together::{relay::Relay, Ask};

/// One of the other phones.
struct Other<T: Toy> {
    run: Run<T>,
    plan: Plan,
    target: Offscreen,
    out: PathBuf,
    size: [u32; 2],
    ppp: f64,
    shots: Vec<(f64, String)>,
    film_next: Option<f64>,
    film_i: usize,
}

pub(super) struct Pair<T: Toy> {
    others: Vec<Other<T>>,
    relay: Relay,
}

/// A plan read as a plan again (Plan holds no Clone), with the main plan's night, motion and chrome.
fn copy(fp: &Plan, plan: &Plan) -> Plan {
    let mut p = Plan {
        size: fp.size,
        ppp: fp.ppp,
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
    p.night = plan.night;
    p.reduce_motion = plan.reduce_motion;
    p.native_chrome = plan.native_chrome;
    p
}

impl<T: Toy> Pair<T> {
    pub(super) fn new(
        gpu: &Gpu,
        name: &str,
        plan: &Plan,
        out: &Path,
        size: [u32; 2],
        ppp: f64,
    ) -> anyhow::Result<Option<Pair<T>>> {
        // (a friend sees the game at the plan's size; a pad is a phone in a hand)
        let mut wanted: Vec<(Plan, String, [u32; 2], f64)> = Vec::new();
        if let Some(fp) = plan.friend.as_deref() {
            let p = copy(fp, plan);
            wanted.push((p, "friend".into(), size, ppp));
        }
        for (i, pp) in plan.pads.iter().enumerate() {
            let p = copy(pp, plan);
            let (s, q) = (p.size.unwrap_or([1179, 2556]), p.ppp.unwrap_or(3.0));
            wanted.push((p, format!("pad{}", i + 1), s, q));
        }
        if wanted.is_empty() {
            return Ok(None);
        }
        let mut others = Vec::new();
        for (fplan, dir, [w, h], ppp) in wanted {
            let run = Run::<T>::new(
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
            let out = out.join(dir);
            std::fs::create_dir_all(&out)?;
            others.push(Other {
                run,
                film_next: fplan.film.as_ref().map(|f| f.from),
                plan: fplan,
                target: Offscreen::new(gpu, w, h),
                out,
                size: [w, h],
                ppp,
                shots,
                film_i: 0,
            });
        }
        Ok(Some(Pair {
            others,
            relay: Relay::new(plan.lag.unwrap_or(0.08)),
        }))
    }
}

/// Before the phones' updates at `t`: the other phones' events, every plan's `together` events, and what
/// the relay delivers by now. Phone 0 is the plan's own; phone `i + 1` is `others[i]`.
pub(super) fn step<T: Toy>(
    pair: &mut Option<Pair<T>>,
    run: &mut Run<T>,
    t: f64,
) -> anyhow::Result<()> {
    let Some(p) = pair else {
        run.asks.clear();
        return Ok(());
    };
    for o in &mut p.others {
        o.run.dispatch(&o.plan.events, t)?;
    }
    for phone in 0..=p.others.len() {
        let asks = std::mem::take(if phone == 0 {
            &mut run.asks
        } else {
            &mut p.others[phone - 1].run.asks
        });
        for a in asks {
            // (the plan's own phone joins its first other's room; every other phone the plan's own)
            let other = if phone == 0 { &p.others[0].run } else { &*run };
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
            host_of(run, p, phone).send(In::Together(ask));
        }
    }
    for (phone, a) in p.relay.due(t) {
        if phone <= p.others.len() {
            host_of(run, p, phone).send(In::Together(a));
        }
    }
    for o in &mut p.others {
        o.run.host.update(t);
    }
    Ok(())
}

fn host_of<'a, T: Toy>(run: &'a mut Run<T>, p: &'a mut Pair<T>, phone: usize) -> &'a mut Host<T> {
    if phone == 0 {
        &mut run.host
    } else {
        &mut p.others[phone - 1].run.host
    }
}

/// After the updates: each phone's socket ops to the relay, and the other phones' shots and films.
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
    let mut all = vec![(0, ours)];
    for (i, o) in p.others.iter_mut().enumerate() {
        all.push((i + 1, o.run.host.take_events()));
    }
    for (phone, evs) in all {
        for e in evs {
            if let Out::Together { together } = e {
                p.relay.op(phone, together, t);
            }
        }
    }
    for o in &mut p.others {
        shoot(o, t, log)?;
    }
    Ok(())
}

/// One other phone's shots and film frame due by `t`.
fn shoot<T: Toy>(p: &mut Other<T>, t: f64, log: &mut dyn Write) -> anyhow::Result<()> {
    let shot_now = p.shots.first().is_some_and(|s| s.0 <= t + 1e-9);
    let film_end = p.plan.film.as_ref().map(|f| f.to).unwrap_or(0.0);
    let film_now = matches!(p.film_next, Some(n) if n <= t + 1e-9 && t <= film_end + 1e-9);
    if !(shot_now || film_now) {
        return Ok(());
    }
    let [w, h] = p.size;
    let fh = &mut p.run.host;
    fh.draw(&p.target.view);
    let px = p.target.read(&fh.ctx.gpu);
    while p.shots.first().is_some_and(|s| s.0 <= t + 1e-9) {
        let (_, name) = p.shots.remove(0);
        let path = p.out.join(format!("{name}.png"));
        write_png(&path, w, h, &px)?;
        crate::shell_json(fh, &p.out.join(format!("{name}.shell.json")), [w, h], p.ppp)?;
        writeln!(
            log,
            "{}'s shot {t:>7.2}s {}",
            dir_name(&p.out),
            path.display()
        )?;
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

fn dir_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The touches to check (none unless asked for; none with a friend, whose answers a touch's shadow, played
/// without the friend, would lack).
pub(super) fn touch_checks(
    plan: &super::Plan,
    opts: &super::Options,
    fps: f64,
    frames: usize,
    paired: bool,
) -> Vec<super::Touch> {
    let asked = opts.tap_check || opts.strict_taps || plan.strict_taps;
    if asked && !paired {
        super::touches(&plan.events, fps, frames)
    } else {
        Vec::new()
    }
}
