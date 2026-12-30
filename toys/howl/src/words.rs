//! A phone's few words: the lines of `data/words.png` (set by `tools/toys/howl/words.py`, in its order), by
//! what they say.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// "You are the first wolf." .. "fifteenth"
    Wolf(u8),
    Hold,
    Slide,
    Off,
    Pack,
    Lone,
    None,
    Wait,
    Call,
}

impl Line {
    pub fn row(self) -> u32 {
        match self {
            Line::Wolf(n) => n.clamp(1, 15) as u32 - 1,
            Line::Hold => 15,
            Line::Slide => 16,
            Line::Off => 17,
            Line::Pack => 18,
            Line::Lone => 19,
            Line::None => 20,
            Line::Wait => 21,
            Line::Call => 22,
        }
    }
}

/// The sheet's rows: how tall each is and each line's width (px).
pub struct Words {
    pub row_px: f32,
    pub widths: Vec<f32>,
}

#[derive(serde::Deserialize)]
struct Sheet {
    row: f32,
    lines: Vec<Entry>,
}

#[derive(serde::Deserialize)]
struct Entry {
    w: f32,
}

impl Words {
    pub fn read(json: &[u8]) -> Option<Words> {
        let s: Sheet = serde_json::from_slice(json).ok()?;
        (s.lines.len() >= 23 && s.row > 0.0).then(|| Words {
            row_px: s.row,
            widths: s.lines.iter().map(|e| e.w.max(1.0)).collect(),
        })
    }

    /// None: the sheet couldn't be read (no words then).
    pub fn none() -> Words {
        Words {
            row_px: 112.0,
            widths: Vec::new(),
        }
    }

    pub fn row(&self, l: Line) -> (u32, f32) {
        let r = l.row();
        (r, self.widths.get(r as usize).copied().unwrap_or(0.0))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_sheet_has_every_line() {
        let w = super::Words::read(include_bytes!("../data/words.json")).expect("the sheet");
        assert_eq!(w.widths.len(), 23);
        assert!(w.row(super::Line::Wolf(15)).1 > 100.0);
    }
}
