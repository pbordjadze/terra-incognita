"""The glory's true colours, for The Brocken Spectre's glory slide (toys/brocken/src/glory_table.rs).

    python3 tools/toys/brocken/glory.py > toys/brocken/src/glory_table.rs

Mie theory (Bohren & Huffman, *Absorption and Scattering of Light by Small Particles*, 1983, the BHMIE
recursions): sunlight scattered straight back by water droplets, at angles 0..ANGLE_MAX degrees from the
antisolar point, at 31 wavelengths from 400 to 700 nm (water's index n(λ) = 1.3240 + 3046 nm²/λ²,
1.343 at 400 nm, 1.333 at 589, 1.330 at 700), for droplets of radius R0 µm whose radii spread by a
relative standard deviation of 0, 8 and 20 % (a Gaussian, 25 radii across ±3σ, each weighted by count).
Each wavelength is divided by its own mean over 9..12°, so what is left is the glory's excess over the
mist's plain backscatter; the spectrum is taken to colour through the CIE 1931 observer (Wyman, Sloan
and Shirley's 2013 multi-lobe fit) under an equal-energy light, then into linear sRGB.

The rings scale as 1/radius, so the toy draws other droplet sizes by scaling this one table (the glory's
lantern rolled on its rails); written out as Rust constants, rows of [r, g, b], one table per spread.
"""

import numpy as np

R0 = 10.0  # µm
ANGLE_MAX = 12.0  # degrees from the antisolar point
N_ANGLE = 192
SPREADS = (0.0, 0.08, 0.20)


def index(lam_nm):
    return 1.3240 + 3046.0 / lam_nm**2


def mie_back(x, m, theta):
    """S1, S2 at scattering angles 180° - theta (radians) for size parameter x, index m (BHMIE)."""
    nstop = int(x + 4.05 * x ** (1 / 3) + 2)
    mx = m * x
    nmx = int(max(nstop, abs(mx)) + 16)
    d = np.zeros(nmx + 1, dtype=complex)
    for n in range(nmx, 0, -1):
        d[n - 1] = n / mx - 1.0 / (d[n] + n / mx)
    mu = np.cos(np.pi - theta)
    pi0 = np.zeros_like(mu)
    pi1 = np.ones_like(mu)
    s1 = np.zeros_like(mu, dtype=complex)
    s2 = np.zeros_like(mu, dtype=complex)
    psi0, psi1 = np.cos(x), np.sin(x)
    chi0, chi1 = -np.sin(x), np.cos(x)
    xi1 = complex(psi1, -chi1)
    for n in range(1, nstop + 1):
        fn = (2 * n + 1) / (n * (n + 1))
        psi = (2 * n - 1) * psi1 / x - psi0
        chi = (2 * n - 1) * chi1 / x - chi0
        xi = complex(psi, -chi)
        a = ((d[n] / m + n / x) * psi - psi1) / ((d[n] / m + n / x) * xi - xi1)
        b = ((d[n] * m + n / x) * psi - psi1) / ((d[n] * m + n / x) * xi - xi1)
        pi = pi1
        tau = n * mu * pi - (n + 1) * pi0
        s1 += fn * (a * pi + b * tau)
        s2 += fn * (a * tau + b * pi)
        psi0, psi1 = psi1, psi
        chi0, chi1 = chi1, chi
        xi1 = complex(psi1, -chi1)
        pi1 = ((2 * n + 1) * mu * pi - (n + 1) * pi0) / n
        pi0 = pi
    return s1, s2


def cie(lam):
    def g(x, mu, s1, s2):
        s = np.where(x < mu, s1, s2)
        return np.exp(-0.5 * ((x - mu) / s) ** 2)

    xb = 1.056 * g(lam, 599.8, 37.9, 31.0) + 0.362 * g(lam, 442.0, 16.0, 26.7) - 0.065 * g(lam, 501.1, 20.4, 26.2)
    yb = 0.821 * g(lam, 568.8, 46.9, 40.5) + 0.286 * g(lam, 530.9, 16.3, 31.1)
    zb = 1.217 * g(lam, 437.0, 11.8, 36.0) + 0.681 * g(lam, 459.0, 26.0, 13.8)
    return np.stack([xb, yb, zb])


XYZ_TO_RGB = np.array([[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]])


def table(spread, lams, theta):
    out = np.zeros((len(lams), len(theta)))
    if spread == 0:
        radii, w = np.array([R0]), np.array([1.0])
    else:
        radii = R0 * (1 + spread * np.linspace(-3, 3, 25))
        w = np.exp(-0.5 * np.linspace(-3, 3, 25) ** 2)
    for i, lam in enumerate(lams):
        acc = np.zeros(len(theta))
        for r, wr in zip(radii, w):
            x = 2 * np.pi * r * 1000 / lam
            s1, s2 = mie_back(x, index(lam), theta)
            acc += wr * 0.5 * (abs(s1) ** 2 + abs(s2) ** 2)
        bg = acc[(theta >= np.radians(9)) & (theta <= np.radians(12))].mean()
        out[i] = acc / bg
    xyz = cie(lams) @ out / cie(lams)[1].sum()
    return (XYZ_TO_RGB @ xyz).T


def main():
    lams = np.linspace(400, 700, 31)
    theta = np.radians(np.linspace(0, ANGLE_MAX, N_ANGLE))
    print("// Written by tools/toys/brocken/glory.py: never edit by hand (its docstring is the method).")
    print(f"/// Droplet radius the tables are for (µm).\npub const R0_UM: f32 = {R0};")
    print(f"/// The tables run from the antisolar point out to this many degrees.\npub const ANGLE_MAX: f32 = {ANGLE_MAX};")
    print(f"/// Rows a table.\npub const N: usize = {N_ANGLE};")
    print("/// The glory's colour over the mist's (1 = plain mist), linear sRGB, for each spread of radii.")
    print(f"pub const SPREADS: [f32; {len(SPREADS)}] = [{', '.join(f'{s:.2}' for s in SPREADS)}];")
    print(f"pub const GLORY: [[[f32; 3]; N]; {len(SPREADS)}] = [")
    for s in SPREADS:
        rgb = table(s, lams, theta)
        print("    [")
        for row in rgb:
            print("        [" + ", ".join(f"{v:.4}" for v in row) + "],")
        print("    ],")
    print("];")


if __name__ == "__main__":
    main()
