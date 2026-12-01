//! `<toy>-check flashes <plans-dir or plan.json>... [--ppp n] [--size WxH] [--reduce-motion] [--seconds n]`:
//! each plan played at 60 frames a second, every frame measured for flashes (flashes.rs: WCAG 2.3.1's
//! general and red flash, more than three a second over a quarter of 10° of the view), one line a plan,
//! failing if any plan flashes. The plan's fingers, night and Reduce Motion as it says (`--reduce-motion`
//! turns Reduce Motion on for every plan); a plan shorter than `--seconds` (default 0) is played on, the
//! toy left alone, to that length. The screen is drawn at half a pixel a point unless `--ppp` says
//! (a flash is a large thing; the measure needs no detail).

use super::*;
// the meter itself, no GPU in it (its tests are the definitions)
#[path = "flashes.rs"]
pub(super) mod meter;
use meter::{Meter, Worst};

/// One plan's flashes, at 60 frames a second.
pub(super) fn flashes_of<T: Toy>(
    gpu: &Gpu,
    name: &str,
    plan: &Plan,
    size: Option<[u32; 2]>,
    ppp: f64,
    at_least: f64,
) -> anyhow::Result<Worst> {
    let [pw, ph] = size.unwrap_or(plan.size.unwrap_or([1179, 2556]));
    let pts = plan.ppp.unwrap_or(3.0);
    let (w, h) = (
        ((pw as f64 / pts) * ppp).round().max(1.0) as u32,
        ((ph as f64 / pts) * ppp).round().max(1.0) as u32,
    );
    let target = Offscreen::new(gpu, w, h);
    let mut run = Run::<T>::new(gpu.clone(), name, plan, w, h, ppp, schedule(&plan.events))?;
    let fps = 60.0;
    let seconds = plan_seconds(plan).max(at_least);
    let mut meter = Meter::new(w, h, ppp, fps);
    for f in 0..(seconds * fps).round() as usize {
        let t = f as f64 / fps;
        run.dispatch(&plan.events, t)?;
        run.host.update(t);
        let _ = run.host.take_events();
        run.host.draw(&target.view);
        meter.frame(&target.read(&run.host.ctx.gpu), w, h);
    }
    Ok(meter.worst)
}

/// How long a plan plays: its `seconds`, or to its last shot or film's end.
fn plan_seconds(plan: &Plan) -> f64 {
    let last_shot = plan
        .shots
        .iter()
        .map(|s| match s {
            Shot::At(t) | Shot::Named { t, .. } => *t,
        })
        .fold(0.0, f64::max);
    let film_end = plan.film.as_ref().map_or(0.0, |f| f.to);
    plan.seconds.unwrap_or(0.0).max(last_shot).max(film_end)
}

/// The command line: one line a plan, exit 1 if any flashed.
pub fn flashes_main<T: Toy>(name: &str, args: &[String]) {
    let flag = |k: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1))
    };
    let size = flag("--size").and_then(|s| {
        let (a, b) = s.split_once('x')?;
        Some([a.parse().ok()?, b.parse().ok()?])
    });
    let ppp = flag("--ppp").and_then(|s| s.parse().ok()).unwrap_or(0.5);
    let at_least = flag("--seconds")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0);
    let still = args.iter().any(|a| a == "--reduce-motion");
    let mut skip = false;
    let given: Vec<&String> = args
        .iter()
        .filter(|a| {
            let was = std::mem::take(&mut skip);
            skip = ["--size", "--ppp", "--seconds"].contains(&a.as_str());
            !was && !a.starts_with("--")
        })
        .collect();
    let r = (|| -> anyhow::Result<bool> {
        anyhow::ensure!(!given.is_empty(), "usage: check flashes <plans-dir or plan.json>... [--ppp n] [--size WxH] [--reduce-motion] [--seconds n]");
        let gpu = gpu()?;
        let mut ok = true;
        for p in plans_in(&given)? {
            let mut plan = read_plan(&p)?;
            plan.reduce_motion |= still;
            let w = flashes_of::<T>(&gpu, name, &plan, size, ppp, at_least)?;
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy())
                .unwrap_or_default();
            let what = if w.red { "red flashes" } else { "flashes" };
            println!(
                "{} {stem}{}: at most {:.1} {what} a second over a quarter of the view (t={:.2} s, near {:.0},{:.0}; limit {})",
                if w.fails() { "FAIL" } else { "ok" },
                if plan.reduce_motion { " (Reduce Motion)" } else { "" },
                w.per_second,
                w.t,
                w.at[0],
                w.at[1],
                meter::LIMIT,
            );
            ok &= !w.fails();
        }
        Ok(ok)
    })();
    match r {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("check: {e:#}");
            std::process::exit(1);
        }
    }
}
