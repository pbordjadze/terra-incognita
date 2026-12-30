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
