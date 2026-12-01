//! The stage and its smoke run for an hour of evenings under random fingers and switch flips, and nothing
//! in them blows up, turns NaN or grows without bound (`cargo test -p brocken --release`).

use brocken::stage::Stage;

#[test]
fn an_hour_of_chaos_stays_finite_and_bounded() {
    let mut s = Stage::new();
    let mut seed = 0x1234_5678u32;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32
    };
    let mut t = 0.0;
    while t < 3600.0 {
        // frames from a smooth 60 Hz to a stalled 0.1 s
        let dt = if rnd() < 0.02 { 0.1 } else { 1.0 / 60.0 };
        match (rnd() * 400.0) as u32 {
            0 => s.goal = Some(s.x + (rnd() - 0.5) * 40.0),
            1 => s.goal = None,
            2 => s.reach = Some([rnd(), rnd()]),
            3 => s.reach = None,
            4 => s.wave = 0.0,
            5 => {
                let i = (rnd() * 3.0) as usize % 3;
                s.on[i] = !s.on[i];
            }
            _ => {}
        }
        s.step(dt);
        s.steps.clear();
        t += dt;
        for v in [
            s.x,
            s.vx,
            s.sun,
            s.spectre.z,
            s.spectre.focus,
            s.glory.z,
            s.seen,
            s.near_m,
            s.mist.top,
        ] {
            assert!(v.is_finite(), "a value went NaN at t = {t}");
        }
        assert!(s.x.abs() <= brocken::stage::RIDGE_M + 1e-3);
        assert!(
            s.spectre.z > 0.0 && s.spectre.z < 3.0,
            "the carriage ran off its runners: {}",
            s.spectre.z
        );
        assert!(s.glory.z > 0.0 && s.glory.z < 4.0);
        assert!(s
            .mist
            .rho
            .iter()
            .all(|r| r.is_finite() && *r >= 0.0 && *r <= 1.5));
        assert!(s
            .pose
            .arm
            .iter()
            .chain(s.pose.leg.iter())
            .all(|a| a.is_finite() && a.abs() < 4.0));
    }
}
