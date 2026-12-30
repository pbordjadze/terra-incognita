use crate::closeup::Knot;
use crate::ink::{Ink, MOST};
use crate::page::{page, Scene};
use crate::relay::{Phase, Relay, CORDS};
use crate::road::{Stage, STAGES};
use crate::scenery::Frame;

/// Every page, at a phone's size and the check's, with a close-up on it and the arrival, fits the
/// plate's marks with room to spare (past `MOST` the margins would be left off).
#[test]
fn every_page_fits_its_marks() {
    let mut most = 0;
    for (w, h) in [(590.0, 1278.0), (1179.0, 2556.0)] {
        for i in 0..=STAGES {
            for x in [1.0, 9.0, 16.5] {
                let mut r = Relay::new(0, 0x1532_0001);
                r.stage_i = i.min(STAGES - 1);
                r.stage = Stage::new(r.seed as u64, r.stage_i, true);
                r.giver.x = x;
                r.giver.breath = 0.1;
                r.changed = [true, false, true, false, false];
                if i == STAGES {
                    r.tally = vec![1, 3, 0, 2, 3, 3, 1, 0];
                    r.phase = Phase::Arrive { t: 4.0 };
                }
                let mut ink = Ink::default();
                let sc = Scene {
                    relay: &r,
                    frame: Frame::new(w, h, [x, r.stage.height(x)]),
                    t: 3.3,
                    calls: &[],
                    leavers: &[],
                    here_for: &[99.0; 8],
                    knot: Some(Knot {
                        age: 1.2,
                        fresh: [true; CORDS],
                        running: true,
                        at: None,
                    }),
                };
                page(&mut ink, &sc);
                most = most.max(ink.len());
            }
        }
    }
    eprintln!("most marks {most} of {MOST}");
    assert!(most < MOST * 3 / 4, "{most}");
}

/// The close-up lies clear of every name, runner and hut on a phone's page, at every stage and along it,
/// with a friend's name beside yours, and no smaller than it was before it could move.
#[test]
fn the_closeup_covers_no_one() {
    for (w, h) in [(390.0, 844.0), (590.0, 1278.0)] {
        for i in 0..STAGES {
            for x in [0.5, 4.0, 9.0, 13.0, 16.5] {
                let mut r = Relay::new(0, 0x1532_0002);
                r.stage_i = i;
                r.stage = Stage::new(r.seed as u64, r.stage_i, true);
                r.giver.x = x;
                r.giver.seat = Some(1);
                r.receiver.seat = Some(0);
                let mut ink = Ink::default();
                let f = Frame::new(w, h, [x + 0.15, r.stage.height(x + 0.15)]);
                let sc = Scene {
                    relay: &r,
                    frame: f,
                    t: 3.3,
                    calls: &[],
                    leavers: &[],
                    here_for: &[99.0; 8],
                    knot: Some(Knot {
                        age: 1.2,
                        fresh: [true; CORDS],
                        running: true,
                        at: None,
                    }),
                };
                let at = page(&mut ink, &sc).expect("laid");
                let fw = f.r - f.l;
                let c = [f.l + at[0] * fw, f.t + at[1] * fw];
                let rad = at[2] * fw;
                assert!(at[2] >= 0.24, "stage {i} at {x}: {at:?}");
                for b in &ink.keep {
                    let dx = (b[0] - c[0]).max(c[0] - b[2]).max(0.0);
                    let dy = (b[1] - c[1]).max(c[1] - b[3]).max(0.0);
                    assert!(dx * dx + dy * dy > rad * rad, "stage {i} at {x}: {b:?}");
                }
            }
        }
    }
}
