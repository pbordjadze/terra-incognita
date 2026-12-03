//! The page's words, set as a Ceefax sub-editor set them, code by code: the header row (the page number,
//! the service, the day and date, and the clock in its last eight characters, as the 1976 specification
//! reserves them); a double-height title on a coloured band; under the chart its years, the page's numbers
//! (a flashing word when something is happening) and the row of coloured links at the foot.

use crate::scene::{Layout, CHART_X};
use crate::teletext::{
    Page, ALPHA, BLUE, CYAN, DOUBLE_HEIGHT, FLASH, GREEN, NEW_BG, RED, WHITE, YELLOW,
};
use crate::years::{date, weekday, FIRST};

const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The page number the set is showing.
pub const NUMBER: u32 = 605;

fn blank(p: &mut Page, r: usize) {
    if let Some(row) = p.bytes.get_mut(r) {
        *row = [0x20; 40];
    }
}

/// Row 0: "P605  CEEFAX 1 605 Tue 17 Feb", the clock in yellow. While the years run the number in the
/// header rolls, as it did while a set searched for its page.
pub fn header(p: &mut Page, year: i32, season: f64, clock: f64, rolling: Option<u32>) {
    blank(p, 0);
    let (y, m, d) = date(year, season);
    let wd = DAYS[weekday(y, m, d) as usize];
    let shown = rolling.unwrap_or(NUMBER);
    p.text(0, 0, &format!("P{NUMBER}"));
    p.put(0, 4, ALPHA + WHITE);
    p.text(
        0,
        6,
        &format!("CEEFAX 1 {shown} {wd} {d:02} {}", MONTHS[(m - 1) as usize]),
    );
    let s = clock.max(0.0) as u64;
    p.put(0, 31, ALPHA + YELLOW);
    p.text(
        0,
        32,
        &format!("{:02}:{:02}/{:02}", (s / 3600) % 24, (s / 60) % 60, s % 60),
    );
}

/// Rows 1 and 2: the title band, double height, the winter beside it.
pub fn title(p: &mut Page, year: i32) {
    blank(p, 1);
    blank(p, 2);
    p.put(1, 0, ALPHA + BLUE);
    p.put(1, 1, NEW_BG);
    p.put(1, 2, ALPHA + YELLOW);
    p.put(1, 3, DOUBLE_HEIGHT);
    p.text(1, 4, "LEMMINGS");
    p.put(1, 13, ALPHA + WHITE);
    p.text(1, 15, "FINSE");
    p.put(1, 21, ALPHA + CYAN);
    p.text(1, 23, &format!("WINTER {}-{:02}", year, (year + 1) % 100));
}

/// The row under the chart: its decades, each under its winter's bar.
pub fn axis(p: &mut Page, l: &Layout) {
    let r = l.chart0 + 3;
    blank(p, r);
    p.put(r, 0, ALPHA + GREEN);
    for decade in 0..6 {
        let x = CHART_X + decade * 10;
        p.text(r, x / 2, &format!("{}", FIRST + decade as i32 * 10));
    }
}

/// What the numbers row says.
pub struct Numbers {
    pub lemmings: usize,
    pub stoats: usize,
    pub owls: usize,
    pub iced: bool,
    pub peak: bool,
}

/// The numbers row and the links row.
pub fn foot(p: &mut Page, l: &Layout, n: &Numbers) {
    let r = l.chart0 + 4;
    blank(p, r);
    p.put(r, 0, ALPHA + YELLOW);
    p.text(r, 1, &format!("LEMMINGS {:<3}", n.lemmings));
    p.put(r, 13, ALPHA + WHITE);
    p.text(r, 14, &format!("STOATS {}", n.stoats));
    p.put(r, 23, ALPHA + WHITE);
    p.text(r, 24, &format!("OWLS {}", n.owls));
    if n.iced || n.peak {
        p.put(r, 31, ALPHA + if n.iced { CYAN } else { YELLOW });
        p.put(r, 32, FLASH);
        p.text(r, 33, if n.iced { "ICED" } else { "PEAK" });
    }
    let f = l.chart0 + 5;
    blank(p, f);
    p.put(f, 0, ALPHA + RED);
    p.text(f, 1, "Snow");
    p.put(f, 9, ALPHA + GREEN);
    p.text(f, 10, "Stoats");
    p.put(f, 19, ALPHA + YELLOW);
    p.text(f, 20, "Owls");
    p.put(f, 28, ALPHA + CYAN);
    p.text(f, 29, "Index");
}
