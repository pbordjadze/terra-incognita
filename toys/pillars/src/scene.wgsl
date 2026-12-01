// The light thrown on the night: what the uncountable far crystals, the sea and the haze send to the lens, as
// exposure (linear light, divided by ESCALE so the film pass can read it back), one pixel a point.
//
// The field's grid is the lamp table, a row a boat: texel 0 is (azimuth, distance in km, strength, 0), texel 1
// its colour. u.scale is the focal length and u.center the horizon's centre, in this layer's pixels; u.p0 is
// (plates' tilt spread, lean x, lean z, share of plates) and u.p1 (fill of the air, sea's facet spread, wind,
// boats). The law is optics.rs's, in small angles; for each ray the crystals along it are integrated in closed
// form (the tilt they need changes steadily with distance, so the sum is a difference of normal integrals).

const H_EYE: f32 = 30.0;
const Y_LAMP: f32 = 5.0;
const Z_TOP: f32 = 900.0;
const S_MIN: f32 = 4.0;
const SIGMA_COL: f32 = 0.9;
const N_ICE: f32 = 1.31;
const N_SEA: f32 = 1.333;
const ESCALE: f32 = 4.0;
// the crystals' number and size, as a brightness (crystals a metre times their face's area, tuned by eye)
const GLOW_K: f32 = 0.000011;
const SEA_K: f32 = 0.0016;
const HALO_K: f32 = 0.4;
// the sea's horizon from 30 m (radians below level), and the far shore of Shimokita across the strait
const DIP: f32 = 0.0031;

struct Lamp { a: f32, d: f32, i: f32, rgb: vec3<f32>, half: f32, parts: vec4<f32> };

fn lamp_at(j: i32) -> Lamp {
  let t0 = textureLoad(field, vec2<i32>(0, j), 0);
  let t1 = textureLoad(field, vec2<i32>(1, j), 0);
  let t2 = textureLoad(field, vec2<i32>(2, j), 0);
  return Lamp(t0.x, max(t0.y * 1000.0, 300.0), t0.z, t1.rgb, t0.w, t2);
}

fn phi(x: f32) -> f32 {
  let y = clamp(x, -6.0, 6.0);
  return 0.5 * (1.0 + tanh(0.7978846 * (y + 0.044715 * y * y * y)));
}

fn fresnel(c: f32, n: f32) -> f32 {
  let r0 = sq((n - 1.0) / (n + 1.0));
  return r0 + (1.0 - r0) * pow(1.0 - clamp(c, 0.0, 1.0), 5.0);
}

// The crystals along the ray (a, e) from an eye h metres up (negative: the eye's mirror under the sea), lit by
// one lamp: their tilts spread `sigma` about `lean`.
fn column(a: f32, e: f32, h: f32, l: Lamp, sigma: f32, lean: vec2<f32>) -> f32 {
  let hl = h - Y_LAMP;
  var s_lo = S_MIN;
  var s_hi = 0.9 * l.d;
  if (e > 1e-4) {
    s_lo = max(s_lo, -h / e);
    s_hi = min(s_hi, (Z_TOP - h) / e);
  } else if (e < -1e-4) {
    s_lo = max(s_lo, (Z_TOP - h) / e);
    s_hi = min(s_hi, -h / e);
  } else if (h < 0.0 || h > Z_TOP) {
    return 0.0;
  }
  if (s_hi <= s_lo) { return 0.0; }
  let tz0 = ((hl + s_lo * e) / (l.d - s_lo) - e) * 0.5;
  let tz1 = ((hl + s_hi * e) / (l.d - s_hi) - e) * 0.5;
  let dphi = abs(phi((tz0 - lean.y) / sigma) - phi((tz1 - lean.y) / sigma));
  if (dphi < 1e-5) { return 0.0; }
  // the crystal along the ray whose fore-and-aft tilt is the commonest stands for the rest
  let b0 = e + 2.0 * lean.y;
  var s = 0.5 * (s_lo + s_hi);
  if (abs(e + b0) > 1e-5) { s = clamp((b0 * l.d - hl) / (e + b0), s_lo, s_hi); }
  let b = (hl + s * e) / (l.d - s);
  let eb = max(abs(e + b), 1e-4);
  let k = l.d / ((l.d - s) * eb);
  let tx = k * (a - l.a);
  // a row of lamps, not a point: its length widens the tilts that see some lamp of it, so the pillar is a
  // column as wide as the row, not a wedge from a point
  let sx = sqrt(sigma * sigma + sq(k * l.half * 0.6));
  let gx = exp(-0.5 * sq((tx - lean.x) / sx)) / (sx * 2.5066);
  let dsdt = 2.0 * (l.d - s) * (l.d - s) / max(abs(e * l.d + hl), 1e-3);
  let r = fresnel(eb * 0.5, N_ICE);
  let rkm = (l.d - s) * 0.001;
  return gx * dsdt * dphi * r / max(rkm * rkm, 0.04) * clumps(a * s, h + e * s);
}

// The crystals are not even: they fall in drifts and clumps, which a breeze and their fall carry through the
// pillars, so each pillar breathes (x across, z the crystal's height, in metres).
fn clumps(x: f32, z: f32) -> f32 {
  let t = u.time;
  let drift = t * (0.6 + u.p1.z * 0.4);
  let p = vec2<f32>((x - drift) / 14.0, (z + t * 1.4) / 20.0);
  let q = vec2<f32>((x - drift * 1.6) / 5.0, (z + t * 1.1) / 7.0);
  let n = noise2(p) * 0.65 + noise2(q + vec2<f32>(7.1, 2.3)) * 0.35;
  return 0.55 + 0.9 * smoothstep(0.3, 0.75, n);
}

// The Light Prop's turning parts in front of a lamp (machine.rs): what share of its light gets through toward
// the ray (a, e), seen from an eye h metres up. d is the place on the screen about the lamp, in points (u.scale
// is the focal length in points), so the parts' patterns are as sharp on the film whatever the boat's distance:
// - a perforated disc: rings of round holes, each ring as many as fit, turning: hard dots sweeping on arcs;
// - wire netting turning: a grid of hard shadow lines;
// - a glass spiral turning: its caustics, thin bright lines winding outward.
// p = (turn, disc, netting, spiral); what isn't in front of a parts goes straight through.
fn parts(a: f32, e: f32, h: f32, l: Lamp) -> f32 {
  let p = l.parts;
  let w = p.y + p.z + p.w;
  if (w < 0.01) { return 1.0; }
  let el = (Y_LAMP - h) / l.d;
  let d = vec2<f32>(a - l.a, e - el) * u.scale;
  let r = length(d);
  let th = atan2(d.y, d.x);
  var v = 1.0 - w;
  if (p.y > 0.01) {
    let sp = 15.0;
    let k = max(round(r / sp), 1.0);
    let n = round(6.2831853 * k);
    let stp = 6.2831853 / n;
    let o = p.x * (1.0 + 4.0 / k) + k * 0.7;
    let ang = round((th - o) / stp) * stp + o;
    let hole = length(d - k * sp * vec2<f32>(cos(ang), sin(ang)));
    v += p.y * (0.1 + 2.3 * (1.0 - smoothstep(4.6, 5.6, hole)));
  }
  if (p.z > 0.01) {
    let c = cos(p.x * 0.7 + 0.5);
    let sn = sin(p.x * 0.7 + 0.5);
    let g = vec2<f32>(c * d.x + sn * d.y, -sn * d.x + c * d.y) / 17.0 + vec2<f32>(p.x * 2.0, 0.0);
    let f = abs(fract(g) - 0.5) * 17.0;
    v += p.z * (0.08 + 1.3 * smoothstep(5.6, 6.6, min(f.x, f.y)));
  }
  if (p.w > 0.01) {
    let f = fract(th * 0.477465 + r / 46.0 - p.x * 2.5);
    let line = 1.0 - smoothstep(0.035, 0.07, min(f, 1.0 - f));
    v += p.w * (0.25 + 3.2 * line);
  }
  return v;
}

// All the crystals' light along a ray, every lamp.
fn crystals(a: f32, e: f32, h: f32) -> vec3<f32> {
  let n = i32(u.p1.w);
  let plates = u.p0.w;
  let lean = u.p0.yz;
  var c = vec3<f32>(0.0);
  for (var j = 0; j < n; j++) {
    let l = lamp_at(j);
    if (l.i < 0.002) { continue; }
    var v = 0.0;
    if (plates > 0.01) { v += plates * column(a, e, h, l, u.p0.x, lean); }
    if (plates < 0.99) { v += (1.0 - plates) * column(a, e, h, l, SIGMA_COL, vec2<f32>(0.0)); }
    if (v > 1e-7) { c += l.rgb * l.i * v * parts(a, e, h, l); }
  }
  return c * GLOW_K * u.p1.x;
}

// The lamps' halo in the moist air, and their glitter path on the sea's facets.
fn lamps(a: f32, e: f32, sea: bool, s_sea: f32, ripple: vec2<f32>, sig_w: f32) -> vec3<f32> {
  let n = i32(u.p1.w);
  var c = vec3<f32>(0.0);
  for (var j = 0; j < n; j++) {
    let l = lamp_at(j);
    if (l.i < 0.002) { continue; }
    let el = -(H_EYE - Y_LAMP) / l.d;
    let rk = l.d * 0.001;
    let th2 = (a - l.a) * (a - l.a) + (e - el) * (e - el);
    var v = HALO_K * (exp(-th2 / 1.8e-6) * 0.5 + exp(-th2 / 3.0e-5) * 0.12 + exp(-th2 / 6.0e-4) * 0.02);
    if (sea && s_sea < l.d) {
      // a facet of the sea halfway between the lamp's light coming down and the eye's line going up
      let bs = Y_LAMP / (l.d - s_sea);
      let ep = -e;
      let t = vec2<f32>(l.d * (a - l.a) / ((l.d - s_sea) * (ep + bs)), (bs - ep) * 0.5) - ripple;
      let pdf = exp(-0.5 * dot(t, t) / (sig_w * sig_w)) / (6.2832 * sig_w * sig_w);
      let rk2 = max((l.d - s_sea) * 0.001, 0.2);
      v += SEA_K * fresnel((ep + bs) * 0.5, N_SEA) * pdf / (4.0 * max(ep, 0.004)) / (rk2 * rk2) * rk * rk;
    }
    c += l.rgb * l.i * v / (rk * rk);
  }
  return c;
}

// The sky's own faint light (airglow, the town behind), brightest low down.
fn sky(e: f32) -> f32 {
  return 0.012 + 0.11 * exp(-max(e, 0.0) / 0.03);
}

// Shimokita's ridge across the strait, 25 to 35 km off (a tangent of elevation at azimuth a).
fn ridge(a: f32) -> f32 {
  let n = noise2(vec2<f32>(a * 24.0, 3.0)) * 0.6 + noise2(vec2<f32>(a * 70.0, 9.0)) * 0.3 + noise2(vec2<f32>(a * 190.0, 1.0)) * 0.1;
  return -DIP + 0.0015 + 0.016 * n * (0.45 + 0.55 * smoothstep(0.17, -0.12, a));
}

// The sea's slope where the ray meets it: wind ripples as a moving pattern, and what the pixel can't resolve
// added to the facets' spread instead (as Cox and Munk measured slopes).
fn sea_slope(a: f32, s: f32, foot: f32) -> vec3<f32> {
  let p = vec2<f32>(a * s, s) * vec2<f32>(0.5, 0.9) + vec2<f32>(u.time * 0.35, u.time * 0.6);
  let q = vec2<f32>(a * s, s) * vec2<f32>(0.12, 0.2) - vec2<f32>(u.time * 0.12, u.time * 0.21);
  let d = 0.35;
  let gx = noise2(p + vec2<f32>(d, 0.0)) - noise2(p - vec2<f32>(d, 0.0)) + 0.6 * (noise2(q + vec2<f32>(d, 0.0)) - noise2(q - vec2<f32>(d, 0.0)));
  let gy = noise2(p + vec2<f32>(0.0, d)) - noise2(p - vec2<f32>(0.0, d)) + 0.6 * (noise2(q + vec2<f32>(0.0, d)) - noise2(q - vec2<f32>(0.0, d)));
  let resolved = clamp(1.6 / max(foot, 1e-3), 0.0, 1.0);
  let amp = 0.09 * (1.0 + abs(u.p1.z) * 0.06);
  return vec3<f32>(vec2<f32>(gx, gy) * amp * resolved, amp * 0.7 * (1.0 - resolved));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let a = (px.x - u.center.x) / u.scale;
  let e = (u.center.y - px.y) / u.scale;
  var c = vec3<f32>(0.0);
  if (e > -DIP) {
    let land = e < ridge(a);
    c = vec3<f32>(select(sky(e), 0.004, land));
    c += crystals(a, e, H_EYE);
    c += lamps(a, e, false, 0.0, vec2<f32>(0.0), 0.05);
  } else {
    let s = min(H_EYE / -e, 19000.0);
    let foot = s * s / (H_EYE * u.scale);
    let sl = sea_slope(a, s, foot);
    let sig_w = sqrt(sq(u.p1.y) + sl.z * sl.z);
    let ep = -e;
    // the sea is the mirror plate: it gives back the sky and the pillars, shaken by its slopes
    let er = ep + 2.0 * sl.y;
    let rf = fresnel(ep, N_SEA);
    c = vec3<f32>(sky(er) * rf * 0.8);
    c += crystals(a + 2.0 * sl.x * ep, er, -H_EYE) * rf * 1.6;
    c += lamps(a, e, true, s, sl.xy, sig_w);
  }
  // stored as a cube root, so the dark sky's faint steps survive eight bits; a whisper of dither as well
  let v = pow(max(c / ESCALE, vec3<f32>(0.0)), vec3<f32>(1.0 / 3.0));
  return vec4<f32>(v + (hash2(px + u.time) - 0.5) / 512.0, 1.0);
}

// a square, written as a product: WGSL's pow is undefined below 0, and NaN there on a phone (ci/regressions.py)
fn sq(x: f32) -> f32 {
  return x * x;
}
