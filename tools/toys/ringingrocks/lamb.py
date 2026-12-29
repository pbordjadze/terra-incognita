"""The modes of a free elastic sphere (Lamb, 1882), for The Ringing Rocks' boulders.

Run: python3 tools/toys/ringingrocks/lamb.py [poisson] [modes]

Prints the lowest roots x = omega a / c_s of Lamb's two frequency equations for a stress-free sphere of
Poisson's ratio `poisson` (default 0.29, diabase: Vs 3.5 km/s, Vp 6.4 km/s), and the Rust table the toy
keeps (`toys/ringingrocks/src/modes.rs`): each mode's x, its kind (T torsional, S spheroidal), its angular
order l and its 2l + 1 degeneracy, which an irregular boulder splits into close lines that beat.

Torsional, order l >= 1:      (l - 1) j_l(x) = x j_{l+1}(x)
Spheroidal, order l (det = 0), with p = x * Vs / Vp:
  | (2l(l-1) - x^2) j_l(p) + 4 p j_{l+1}(p)      2l(l+1) ((l-1) j_l(x) - x j_{l+1}(x)) |
  | 2 ((l-1) j_l(p) - p j_{l+1}(p))               (2(l^2-1) - x^2) j_l(x) + 2 x j_{l+1}(x) |
(l = 0, the breathing mode: x^2 j_0(p) = 4 p j_1(p).) Roots found by a scan and bisection; no
dependencies beyond the standard library.
"""

import math
import sys


def sph_j(n: int, x: float) -> float:
    """The spherical Bessel function j_n(x): its power series below x = n + 2 (where upward recurrence
    loses every digit), upward recurrence above."""
    if x < n + 2.0:
        term = 1.0
        for k in range(1, n + 1):
            term *= x / (2 * k + 1)
        total, k = term, 0
        while abs(term) > 1e-18 * max(abs(total), 1e-300):
            k += 1
            term *= -x * x / (2 * k * (2 * n + 2 * k + 1))
            total += term
            if k > 200:
                break
        return total
    j0 = math.sin(x) / x
    if n == 0:
        return j0
    j1 = math.sin(x) / (x * x) - math.cos(x) / x
    a, b = j0, j1
    for k in range(1, n):
        a, b = b, (2 * k + 1) / x * b - a
    return b


def torsional(l: int, x: float) -> float:
    return (l - 1) * sph_j(l, x) - x * sph_j(l + 1, x)


def spheroidal(l: int, x: float, ratio: float) -> float:
    p = x * ratio
    if l == 0:
        return x * x * sph_j(0, p) - 4 * p * sph_j(1, p)
    a11 = (2 * l * (l - 1) - x * x) * sph_j(l, p) + 4 * p * sph_j(l + 1, p)
    a12 = 2 * l * (l + 1) * ((l - 1) * sph_j(l, x) - x * sph_j(l + 1, x))
    a21 = 2 * ((l - 1) * sph_j(l, p) - p * sph_j(l + 1, p))
    a22 = (2 * (l * l - 1) - x * x) * sph_j(l, x) + 2 * x * sph_j(l + 1, x)
    return a11 * a22 - a12 * a21


def roots(f, lo: float, hi: float, step: float = 0.002) -> list[float]:
    out: list[float] = []
    x, fx = lo, f(lo)
    while x < hi:
        y = x + step
        fy = f(y)
        if fx == 0.0 or fx * fy < 0.0:
            a, b, fa = x, y, fx
            for _ in range(60):
                m = 0.5 * (a + b)
                fm = f(m)
                if fa * fm <= 0.0:
                    b = m
                else:
                    a, fa = m, fm
            out.append(0.5 * (a + b))
        x, fx = y, fy
    return out


def main() -> None:
    nu = float(sys.argv[1]) if len(sys.argv) > 1 else 0.29
    count = int(sys.argv[2]) if len(sys.argv) > 2 else 10
    # Vs / Vp from Poisson's ratio
    ratio = math.sqrt((1 - 2 * nu) / (2 * (1 - nu)))
    modes: list[tuple[float, str, int]] = []
    for l in range(1, 7):
        modes += [(x, "T", l) for x in roots(lambda x, l=l: torsional(l, x), 0.5, 9.0)]
    for l in range(7):
        found = roots(lambda x, l=l: spheroidal(l, x, ratio), 0.5, 9.0)
        modes += [(x, "S", l) for x in found]
    # l = 1 torsional is a rigid turn (x = 0 is its only root below the first real one), and l = 1
    # spheroidal's lowest root is a real mode; drop nothing else
    modes.sort()
    modes = modes[:count]
    print(f"# Poisson's ratio {nu}, Vs/Vp {ratio:.4f}")
    for x, kind, l in modes:
        print(f"{kind}{l}: x = {x:.4f}  ({x / modes[0][0]:.4f} of the lowest)")
    print(f"pub const MODES: [(f32, u8, u8); {len(modes)}] = [")
    for x, kind, l in modes:
        print(f"    ({x:.4f}, b'{kind}', {l}),")
    print("];")


if __name__ == "__main__":
    main()
