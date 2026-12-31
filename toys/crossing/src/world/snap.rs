//! The keeper's herd packed small: each animal its state and where it stands in three bytes, written four
//! letters to the three bytes from a 64-letter alphabet that needs no escaping in JSON; the crocodiles the
//! same. Half the herd goes in each world the keeper sends (`HALF`), so the whole herd every second.

use crate::herd::{Croc, Herd, State, MOST, Z_FOOT, Z_NEAR};

/// How many animals one world message carries (half the herd).
pub const HALF: usize = MOST / 2;

const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Where an animal can be, packed: x across 80 m in 10 bits, z across 128 m in 11 bits.
const X0: f64 = -40.0;
const XS: f64 = 80.0;
const Z0: f64 = -8.0;
const ZS: f64 = 128.0;

fn quant(v: f64, lo: f64, span: f64, bits: u32) -> u32 {
    let most = ((1u32 << bits) - 1) as f64;
    (((v - lo) / span).clamp(0.0, 1.0) * most).round() as u32
}

fn unquant(q: u32, lo: f64, span: f64, bits: u32) -> f64 {
    lo + q as f64 / ((1u32 << bits) - 1) as f64 * span
}

fn put24(out: &mut String, v: u32) {
    for k in (0..4).rev() {
        out.push(ABC[((v >> (6 * k)) & 63) as usize] as char);
    }
}

fn letter(c: u8) -> Option<u32> {
    ABC.iter().position(|&a| a == c).map(|p| p as u32)
}

/// Each run of four letters as its 24 bits: None if any letter is not the alphabet's, or the length is off.
fn words(d: &str) -> Option<Vec<u32>> {
    let b = d.as_bytes();
    if !b.len().is_multiple_of(4) {
        return None;
    }
    b.chunks(4)
        .map(|w| w.iter().try_fold(0u32, |v, &c| Some((v << 6) | letter(c)?)))
        .collect()
}

/// The herd's animals `from..from + HALF`, packed.
pub fn pack(herd: &Herd, from: usize) -> String {
    let mut out = String::with_capacity(HALF * 4);
    for a in herd.b.iter().skip(from).take(HALF) {
        let v = (quant(a.x, X0, XS, 10) << 14) | (quant(a.z, Z0, ZS, 11) << 3) | a.state as u32;
        put24(&mut out, v);
    }
    out
}

/// A packed run of animals: each (state, x, z). None if anything in it is not as `pack` writes.
pub fn unpack(d: &str) -> Option<Vec<(State, f64, f64)>> {
    if d.len() > HALF * 4 {
        return None;
    }
    words(d)?
        .into_iter()
        .map(|v| {
            let s = State::from_u8((v & 7) as u8)?;
            let z = unquant((v >> 3) & 2047, Z0, ZS, 11);
            let x = unquant(v >> 14, X0, XS, 10);
            Some((s, x, z))
        })
        .collect()
}

/// The crocodiles: x across 64 m in 10 bits, z across the river in 9, which way it lies in 4, under in 1.
pub fn pack_crocs(crocs: &[Croc]) -> String {
    let mut out = String::with_capacity(crocs.len() * 4);
    for c in crocs {
        let face = (c.face.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * 16.0).round()
            as u32
            % 16;
        let v = (quant(c.x, -32.0, 64.0, 10) << 14)
            | (quant(c.z, Z_NEAR, Z_FOOT - Z_NEAR, 9) << 5)
            | (face << 1)
            | u32::from(c.under > 0.0);
        put24(&mut out, v);
    }
    out
}

/// The crocodiles packed: each (x, z, face, under). None if anything is off.
pub fn unpack_crocs(r: &str, n: usize) -> Option<Vec<([f64; 3], bool)>> {
    let w = words(r)?;
    if w.len() != n {
        return None;
    }
    Some(
        w.into_iter()
            .map(|v| {
                let x = unquant(v >> 14, -32.0, 64.0, 10);
                let z = unquant((v >> 5) & 511, Z_NEAR, Z_FOOT - Z_NEAR, 9);
                let face = ((v >> 1) & 15) as f64 / 16.0 * std::f64::consts::TAU;
                ([x, z, face], v & 1 == 1)
            })
            .collect(),
    )
}

/// What the keeper's world says of its animals `from..`, put to this phone's herd (never the reader's own).
pub fn apply(herd: &mut Herd, from: usize, d: &[(State, f64, f64)]) {
    for (k, &(s, x, z)) in d.iter().enumerate() {
        herd.apply(from + k, s, x, z);
    }
}

/// What it says of the crocodiles.
pub fn apply_crocs(herd: &mut Herd, r: &[([f64; 3], bool)]) {
    for (c, &(seen, under)) in herd.crocs.iter_mut().zip(r) {
        c.seen = Some(seen);
        if under && c.under <= 0.0 {
            c.under = 1e6;
        } else if !under && c.under > 0.0 {
            c.under = 0.0;
            c.x = seen[0];
            c.z = seen[1];
        }
    }
}

/// The most of the other half's animals one world tells of as news (each six letters).
pub const MOST_NEWS: usize = 24;

/// The animals `idx` (of the half not carried), told of as news: each its number, state and place in six
/// letters, so a phone hears a jump within one world rather than when its half next comes round.
pub fn pack_news(herd: &Herd, idx: &[usize]) -> String {
    let mut out = String::with_capacity(idx.len().min(MOST_NEWS) * 6);
    for &i in idx.iter().take(MOST_NEWS) {
        let Some(a) = herd.b.get(i) else {
            continue;
        };
        let v = ((i as u64) << 24)
            | (u64::from(quant(a.x, X0, XS, 10)) << 14)
            | (u64::from(quant(a.z, Z0, ZS, 11)) << 3)
            | a.state as u64;
        for k in (0..6).rev() {
            out.push(ABC[((v >> (6 * k)) & 63) as usize] as char);
        }
    }
    out
}

/// News packed: each (number, state, x, z). None if anything in it is not as `pack_news` writes.
pub fn unpack_news(j: &str) -> Option<Vec<(usize, State, f64, f64)>> {
    let b = j.as_bytes();
    if !b.len().is_multiple_of(6) || b.len() > MOST_NEWS * 6 {
        return None;
    }
    b.chunks(6)
        .map(|w| {
            let v = w
                .iter()
                .try_fold(0u64, |v, &c| Some((v << 6) | u64::from(letter(c)?)))?;
            let i = (v >> 24) as usize;
            let s = State::from_u8((v & 7) as u8)?;
            let z = unquant(((v >> 3) & 2047) as u32, Z0, ZS, 11);
            let x = unquant(((v >> 14) & 1023) as u32, X0, XS, 10);
            (i < MOST).then_some((i, s, x, z))
        })
        .collect()
}
