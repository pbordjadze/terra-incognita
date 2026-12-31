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
//!
//! For a world toy (`together::Together::world`) both phones join its world by themselves (no `together`
//! events needed), and a plan's `"world": N` adds N strangers to it (check_world.rs), so it can film a crowd.

use super::world::Strangers;
use super::*;
use crate::chrome::{In, Out};
use crate::together::{relay::Relay, Ask};

/// The relay between the phones, the friend if there is one, and the strangers if the plan asks for them.
pub(super) struct Pair<T: Toy> {
    relay: Relay,
    mate: Option<Mate<T>>,
    strangers: Option<Strangers>,
}

/// The friend's phone.
struct Mate<T: Toy> {
    friend: Run<T>,
    plan: Plan,
    target: Offscreen,
    out: PathBuf,
    size: [u32; 2],
    ppp: f64,
    shots: Vec<(f64, String)>,
    film_next: Option<f64>,
    film_i: usize,
}

impl<T: Toy> Pair<T> {
    /// The pair for `plan`, if it has a friend or strangers (the phone's line then allowed a world).
    pub(super) fn new(
        gpu: &Gpu,
        name: &str,
        plan: &Plan,
        out: &Path,
        size: [u32; 2],
        ppp: f64,
        run: &mut Run<T>,
    ) -> anyhow::Result<Option<Pair<T>>> {
        let mate = Mate::new(gpu, name, plan, out, size, ppp)?;
        if mate.is_none() && plan.world == 0 {
            return Ok(None);
        }
        let world = run.host.toy.together().is_some_and(|g| g.world);
        if plan.world > 0 && !world {
            anyhow::bail!(
                "\"world\": {} needs a world toy (Toy::together: Together::world)",
                plan.world
            );
        }
        run.host.ctx.together.allow_world();
        Ok(Some(Pair {
            relay: Relay::new(plan.lag.unwrap_or(0.08)),
            mate,
            strangers: (plan.world > 0).then(|| Strangers::new(plan.world, 0x0057_A4E5, 2, false)),
        }))
    }
}

impl<T: Toy> Mate<T> {
    fn new(
        gpu: &Gpu,
        name: &str,
        plan: &Plan,
        out: &Path,
        [w, h]: [u32; 2],
        ppp: f64,
    ) -> anyhow::Result<Option<Mate<T>>> {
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
        let mut friend = Run::<T>::new(
            gpu.clone(),
            name,
            &fplan,
            w,
            h,
            ppp,
            schedule(&fplan.events),
        )?;
        friend.host.ctx.together.allow_world();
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
        Ok(Some(Mate {
            friend,
            film_next: fplan.film.as_ref().map(|f| f.from),
            plan: fplan,
            target: Offscreen::new(gpu, w, h),
            out,
            size: [w, h],
            ppp,
            shots,
            film_i: 0,
        }))
    }
}

/// Before the phones' updates at `t`: the friend's events, both plans' `together` events, what the relay
/// delivers by now, and the strangers' frame.
pub(super) fn step<T: Toy>(
    pair: &mut Option<Pair<T>>,
    run: &mut Run<T>,
    t: f64,
) -> anyhow::Result<()> {
    let Some(p) = pair else {
        run.asks.clear();
        return Ok(());
    };
    if let Some(m) = p.mate.as_mut() {
        m.friend.dispatch(&m.plan.events, t)?;
    }
    asks(p, run, t)?;
    let g = run.host.toy.together();
    for (phone, a) in p.relay.due(t) {
        match (&mut p.strangers, &g) {
            (Some(s), Some(g)) if s.holds(phone) => s.deliver(phone, a, g),
            _ => {
                if let Some(h) = phone_host(run, &mut p.mate, phone) {
                    h.send(In::Together(a));
                }
            }
        }
    }
    if let (Some(s), Some(g)) = (p.strangers.as_mut(), g.as_ref()) {
        s.step(&run.host.toy, g, &mut p.relay, t);
    }
    if let Some(m) = p.mate.as_mut() {
        m.friend.host.update(t);
    }
    Ok(())
}

/// Both plans' `together` events due now.
fn asks<T: Toy>(p: &mut Pair<T>, run: &mut Run<T>, t: f64) -> anyhow::Result<()> {
    for phone in 0..2 {
        let asks = match (phone, p.mate.as_mut()) {
            (0, _) => std::mem::take(&mut run.asks),
            (_, Some(m)) => std::mem::take(&mut m.friend.asks),
            (_, None) => continue,
        };
        for a in asks {
            let other = match (phone, p.mate.as_ref()) {
                (0, Some(m)) => Some(&m.friend),
                (0, None) => None,
                _ => Some(&*run),
            };
            let ask = match a.as_str() {
                "start" => Ask::Start,
                "leave" => Ask::Leave,
                "join" => match other.and_then(|o| o.host.ctx.together.code()) {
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
            if let Some(h) = phone_host(run, &mut p.mate, phone) {
                h.send(In::Together(ask));
            }
        }
    }
    Ok(())
}

/// Phone 0's host or the friend's (phone 1), if there is one.
fn phone_host<'a, T: Toy>(
    run: &'a mut Run<T>,
    mate: &'a mut Option<Mate<T>>,
    phone: usize,
) -> Option<&'a mut Host<T>> {
    match phone {
        0 => Some(&mut run.host),
        1 => mate.as_mut().map(|m| &mut m.friend.host),
        _ => None,
    }
}

/// After the updates: each phone's socket ops to the relay, and the friend's shots and film.
pub(super) fn events<T: Toy>(
    pair: &mut Option<Pair<T>>,
    host: &mut Host<T>,
    t: f64,
    log: &mut dyn Write,
) -> anyhow::Result<()> {
    let ours = host.take_events();
    let Some(pr) = pair else {
        return Ok(());
    };
    let theirs = pr
        .mate
        .as_mut()
        .map(|m| m.friend.host.take_events())
        .unwrap_or_default();
    for (phone, evs) in [(0, ours), (1, theirs)] {
        for e in evs {
            if let Out::Together { together } = e {
                pr.relay.op(phone, together, t);
            }
        }
    }
    let Some(p) = pr.mate.as_mut() else {
        return Ok(());
    };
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
