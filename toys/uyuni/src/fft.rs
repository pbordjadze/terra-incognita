//! A small radix-2 FFT for the convection's square, periodic grid (salt.rs): complex numbers as `[re, im]`.

pub type C = [f32; 2];

/// The twiddles and bit reversal of one power-of-two length.
pub struct Fft {
    n: usize,
    tw: Vec<C>,
    rev: Vec<usize>,
}

impl Fft {
    pub fn new(n: usize) -> Fft {
        assert!(n.is_power_of_two());
        let bits = n.trailing_zeros();
        let rev = (0..n)
            .map(|i| {
                if bits == 0 {
                    0
                } else {
                    i.reverse_bits() >> (usize::BITS - bits)
                }
            })
            .collect();
        let tw = (0..n / 2)
            .map(|k| {
                let a = -2.0 * std::f32::consts::PI * k as f32 / n as f32;
                [a.cos(), a.sin()]
            })
            .collect();
        Fft { n, tw, rev }
    }

    /// One transform in place over `n` values `stride` apart from `at`; `inverse` conjugates the twiddles
    /// (unscaled: the caller divides).
    fn line(&self, d: &mut [C], at: usize, stride: usize, inverse: bool) {
        let n = self.n;
        for i in 0..n {
            let j = self.rev[i];
            if j > i {
                d.swap(at + i * stride, at + j * stride);
            }
        }
        let mut len = 2;
        while len <= n {
            let step = n / len;
            for start in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let w = self.tw[k * step];
                    let w = if inverse { [w[0], -w[1]] } else { w };
                    let a = at + (start + k) * stride;
                    let b = at + (start + k + len / 2) * stride;
                    let (x, y) = (d[a], d[b]);
                    let t = [y[0] * w[0] - y[1] * w[1], y[0] * w[1] + y[1] * w[0]];
                    d[a] = [x[0] + t[0], x[1] + t[1]];
                    d[b] = [x[0] - t[0], x[1] - t[1]];
                }
            }
            len <<= 1;
        }
    }

    /// The 2D transform of an `n` by `n` grid, rows then columns; the inverse is scaled by 1/n².
    pub fn grid(&self, d: &mut [C], inverse: bool) {
        let n = self.n;
        for r in 0..n {
            self.line(d, r * n, 1, inverse);
        }
        for c in 0..n {
            self.line(d, c, n, inverse);
        }
        if inverse {
            let s = 1.0 / (n * n) as f32;
            for v in d.iter_mut() {
                v[0] *= s;
                v[1] *= s;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let f = Fft::new(8);
        let orig: Vec<C> = (0..64).map(|i| [(i as f32 * 0.37).sin(), 0.0]).collect();
        let mut d = orig.clone();
        f.grid(&mut d, false);
        f.grid(&mut d, true);
        for (a, b) in d.iter().zip(&orig) {
            assert!((a[0] - b[0]).abs() < 1e-4 && a[1].abs() < 1e-4);
        }
    }
}
