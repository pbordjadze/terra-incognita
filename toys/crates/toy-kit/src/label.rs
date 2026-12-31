//! Words a toy places on its picture (`Toy::label`), as the shells take them. (Split from lib.rs at 800 lines.)

/// Words a toy places (`Toy::label`): a box in points (left, top, width, height), how shown it is (0..1),
/// and its lines: the first a heading, the second quieter, the rest plain; dark ink (on a light ground)
/// or light.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Label {
    pub at: [f64; 4],
    pub alpha: f64,
    pub dark: bool,
    pub lines: Vec<String>,
}

impl Label {
    /// As the shell takes it: the box, the alpha and the ink (1 dark) on a first line, tab-separated, then
    /// a line each.
    pub fn text(&self) -> String {
        let mut t = format!(
            "{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.3}\t{}\n",
            self.at[0],
            self.at[1],
            self.at[2],
            self.at[3],
            self.alpha.clamp(0.0, 1.0),
            self.dark as u8
        );
        for l in &self.lines {
            t.push_str(&l.replace(['\n', '\0'], " "));
            t.push('\n');
        }
        t
    }
}
