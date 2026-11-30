//! A sound file the reader chose, decoded (`Toy::opened`), and the WAV reader the headless check opens one
//! with; kept apart from lib.rs so the toy's trait and its host stay short.

/// A decoded sound file (`Toy::opened`): its name (the file's, without its extension), its sample rate
/// and its two channels (a mono file's are the same).
pub struct AudioFile {
    pub name: String,
    pub rate: f64,
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl AudioFile {
    /// A WAV file (PCM 8, 16, 24 or 32 bit, or 32-bit float; any channels, the first two kept).
    pub fn wav(path: &std::path::Path) -> anyhow::Result<AudioFile> {
        let b = std::fs::read(path)?;
        anyhow::ensure!(
            b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE",
            "{}: not a WAV file",
            path.display()
        );
        let (mut fmt, mut data) = (None, None);
        let mut i = 12;
        while i + 8 <= b.len() {
            let n = u32::from_le_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
            let body = &b[i + 8..(i + 8 + n).min(b.len())];
            match &b[i..i + 4] {
                b"fmt " => fmt = Some(body),
                b"data" => data = Some(body),
                _ => {}
            }
            i += 8 + n + (n & 1);
        }
        let (f, d) = (
            fmt.ok_or_else(|| anyhow::anyhow!("no fmt chunk"))?,
            data.ok_or_else(|| anyhow::anyhow!("no data chunk"))?,
        );
        anyhow::ensure!(f.len() >= 16, "short fmt chunk");
        let tag = u16::from_le_bytes([f[0], f[1]]);
        let ch = u16::from_le_bytes([f[2], f[3]]).max(1) as usize;
        let rate = u32::from_le_bytes(f[4..8].try_into().unwrap()) as f64;
        let bits = u16::from_le_bytes([f[14], f[15]]) as usize;
        let tag = if tag == 0xFFFE && f.len() >= 26 {
            u16::from_le_bytes([f[24], f[25]])
        } else {
            tag
        };
        let w = bits / 8;
        anyhow::ensure!(w > 0, "zero-width samples");
        let sample = |s: &[u8]| -> f32 {
            match (tag, bits) {
                (3, 32) => Some(f32::from_le_bytes(s.try_into().unwrap()))
                    .filter(|x| x.is_finite())
                    .unwrap_or(0.0),
                (_, 8) => (s[0] as f32 - 128.0) / 128.0,
                (_, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0,
                (_, 24) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f32 / 8388608.0,
                (_, 32) => i32::from_le_bytes(s.try_into().unwrap()) as f32 / 2147483648.0,
                _ => 0.0,
            }
        };
        let frames = d.len() / (w * ch);
        let (mut left, mut right) = (Vec::with_capacity(frames), Vec::with_capacity(frames));
        for k in 0..frames {
            let at = k * w * ch;
            left.push(sample(&d[at..at + w]));
            right.push(if ch > 1 {
                sample(&d[at + w..at + 2 * w])
            } else {
                sample(&d[at..at + w])
            });
        }
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(AudioFile {
            name,
            rate,
            left,
            right,
        })
    }
}
