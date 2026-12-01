//! The plates out of their box a band of rows at a time: the lanterns' plate alone is 1280 × 2112, and
//! decoding it whole took one warming slice past the frame budget (the monkey's `slice_ms`). Rows come out
//! of the PNG as it inflates, so each `warm` slice takes a fixed band (the same on every run and every
//! platform, with no clock to read) and the show opens when the last row is in.

use std::io::Cursor;
use toy_kit::gpu::textures::Pixels;

/// Pixels a slice decodes (about 300 thousand: a few milliseconds on a phone).
const PER_SLICE: u32 = 300_000;

pub struct Unpack {
    reader: png::Reader<Cursor<Vec<u8>>>,
    channels: u32,
    width: u32,
    height: u32,
    row: u32,
    out: Vec<u8>,
}

impl Unpack {
    /// Reads the plate's header: `channels` 4 (RGBA) or 1 (grey).
    pub fn open(bytes: Vec<u8>, channels: u32) -> anyhow::Result<Self> {
        let mut d = png::Decoder::new(Cursor::new(bytes));
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let reader = d.read_info()?;
        let (width, height) = (reader.info().width, reader.info().height);
        anyhow::ensure!(!reader.info().interlaced, "an interlaced plate");
        let out = Vec::with_capacity(width as usize * height as usize * channels as usize);
        Ok(Self {
            reader,
            channels,
            width,
            height,
            row: 0,
            out,
        })
    }

    /// One slice's band of rows; the whole plate once its last row is in.
    pub fn step(&mut self) -> anyhow::Result<Option<Pixels>> {
        let (colour, _) = self.reader.output_color_type();
        let band = (PER_SLICE / self.width.max(1)).max(1);
        let end = (self.row + band).min(self.height);
        while self.row < end {
            let row = self
                .reader
                .next_row()?
                .ok_or_else(|| anyhow::anyhow!("the plate ends early"))?;
            push(&mut self.out, row.data(), colour, self.channels)?;
            self.row += 1;
        }
        if self.row < self.height {
            return Ok(None);
        }
        Ok(Some(Pixels {
            width: self.width,
            height: self.height,
            channels: self.channels,
            data: std::mem::take(&mut self.out),
        }))
    }
}

/// One row as the show takes it: RGBA, or grey.
fn push(
    out: &mut Vec<u8>,
    src: &[u8],
    colour: png::ColorType,
    channels: u32,
) -> anyhow::Result<()> {
    use png::ColorType::{Grayscale, GrayscaleAlpha, Rgb, Rgba};
    match (colour, channels) {
        (Rgba, 4) | (Grayscale, 1) => out.extend_from_slice(src),
        (Rgb, 4) => src
            .as_chunks::<3>()
            .0
            .iter()
            .for_each(|&[r, g, b]| out.extend_from_slice(&[r, g, b, 255])),
        (Grayscale, 4) => src
            .iter()
            .for_each(|&g| out.extend_from_slice(&[g, g, g, 255])),
        (GrayscaleAlpha, 1) => out.extend(src.iter().step_by(2)),
        (c, n) => anyhow::bail!("a {c:?} plate where the show wants {n} channels"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The banded unpacking gives the same pixels as the kit's one-go decode.
    #[test]
    fn same_as_whole() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        for (name, ch) in [("lanterns.png", 4), ("scenery.png", 4), ("washi.png", 1)] {
            let bytes = std::fs::read(dir.join(name)).unwrap();
            let whole = toy_kit::gpu::textures::decode(&bytes, ch).unwrap();
            let mut u = Unpack::open(bytes, ch).unwrap();
            let banded = loop {
                if let Some(p) = u.step().unwrap() {
                    break p;
                }
            };
            assert_eq!((banded.width, banded.height), (whole.width, whole.height));
            assert!(banded.data == whole.data, "{name} differs");
        }
    }
}
