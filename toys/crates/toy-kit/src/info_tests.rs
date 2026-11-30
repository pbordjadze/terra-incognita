//! info.rs's tests, kept beside it so the mark's code stays short.
use super::*;

fn tap(info: &mut Info, id: u64, at: [f64; 2], m: Marks) -> Route {
    let pts = [390.0, 844.0];
    let down = PointerEvent {
        id,
        phase: Phase::Down,
        x: at[0],
        y: at[1],
        t: 0.0,
    };
    let r = info.route(&down, pts, m);
    if !matches!(r, Route::Taken) {
        return r;
    }
    info.route(
        &PointerEvent {
            phase: Phase::Up,
            ..down
        },
        pts,
        m,
    )
}

#[test]
fn one_mark_opens_and_any_tap_closes() {
    let pts = [390.0, 844.0];
    let all = Marks {
        demo: true,
        rules: true,
        origins: true,
        switches: true,
        off: false,
    };
    let mut info = Info::default();
    assert!(matches!(
        tap(&mut info, 1, Info::spot(pts), all),
        Route::Open
    ));
    // where the other marks were is the toy's now
    assert!(matches!(
        tap(&mut info, 2, [pts[0] - 26.0 - 44.0, pts[1] - 34.0], all),
        Route::Toy
    ));
    // a toy with no mark: its place is the toy's
    assert!(matches!(
        tap(&mut info, 3, Info::spot(pts), Marks::default()),
        Route::Toy
    ));
    info.show_rules(Some(Rules::new(&["a", "b"], "c")));
    assert_eq!(info.rules().unwrap().text(), "a\nb\n\nc");
    assert!(info.is_open() && info.sheet_open());
    // the origins take the rules' place
    info.show_origins(Some(Rules::new(&["d"], "")));
    assert!(info.rules().is_none() && info.origins().is_some());
    // a tap anywhere closes it and is not the toy's
    assert!(matches!(
        tap(&mut info, 4, [100.0, 100.0], all),
        Route::Taken
    ));
    assert!(!info.is_open() && !info.sheet_open());
    // a tap on the mark while the sheet shows only closes it
    info.show_rules(Some(Rules::new(&["a"], "")));
    assert!(matches!(
        tap(&mut info, 5, Info::spot(pts), all),
        Route::Taken
    ));
    assert!(!info.is_open());
    // where the frame draws its own mark, the corner is the toy's
    info.native = true;
    assert!(matches!(
        tap(&mut info, 6, Info::spot(pts), all),
        Route::Toy
    ));
}

#[test]
fn a_style_is_credited_under_the_rules() {
    let s = Style {
        name: "BEFLIX",
        maker: "Ken Knowlton",
        place: "Bell Labs, New Jersey",
        year: 1963,
    };
    let r = s.under(Rules::lines(&["a"]));
    assert_eq!(
        r.text(),
        "a\n\nDrawn in the style of BEFLIX: Ken Knowlton, Bell Labs, New Jersey, 1963."
    );
    assert!(s
        .under(Rules::new(&["a"], "n"))
        .text()
        .ends_with("n\nDrawn in the style of BEFLIX: Ken Knowlton, Bell Labs, New Jersey, 1963."));
}

#[test]
fn a_demo_alone_has_no_sheet() {
    let m = Marks {
        demo: true,
        ..Marks::default()
    };
    assert!(m.any() && !m.sheet());
    let s = Marks {
        switches: true,
        ..Marks::default()
    };
    assert!(s.any() && s.sheet());
}
