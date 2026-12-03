// The set, exposed once a drawing: modelled clay ground, the painted backcloth, the clay figures, the
// studio's lamps. Every figure is a sculpted shape (a distance field in its own frame), posed by the
// animator's hand (pose.rs) and roughened by fingers that touched it since the last exposure.

struct U { h: array<vec4<f32>, 8>, f: array<vec4<f32>, 80> };
@group(0) @binding(0) var<uniform> u: U;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

const CLOTH: f32 = 46.0;
const KEY: vec3<f32> = vec3<f32>(-0.62, 0.52, -0.42);

fn hash3(p: vec3<f32>) -> f32 { return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453); }
fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise3(p: vec3<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  let a = mix(mix(hash3(i), hash3(i + vec3(1.0, 0.0, 0.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 0.0)), hash3(i + vec3(1.0, 1.0, 0.0)), w.x), w.y);
  let b = mix(mix(hash3(i + vec3(0.0, 0.0, 1.0)), hash3(i + vec3(1.0, 0.0, 1.0)), w.x), mix(hash3(i + vec3(0.0, 1.0, 1.0)), hash3(i + vec3(1.0, 1.0, 1.0)), w.x), w.y);
  return mix(a, b, w.z);
}
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

fn ell(p: vec3<f32>, r: vec3<f32>) -> f32 {
  let k0 = length(p / r); let k1 = length(p / (r * r));
  return k0 * (k0 - 1.0) / max(k1, 1e-5);
}
fn cone(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, ra: f32, rb: f32) -> f32 {
  let pa = p - a; let ba = b - a;
  let h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(pa - ba * h) - mix(ra, rb, h);
}
fn smin(a: f32, b: f32, k: f32) -> f32 {
  let h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
  return mix(b, a, h) - k * h * (1.0 - h);
}
fn roty(p: vec3<f32>, a: f32) -> vec3<f32> {
  let c = cos(a); let s = sin(a);
  return vec3<f32>(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);
}
fn rotz(p: vec3<f32>, a: f32) -> vec3<f32> {
  let c = cos(a); let s = sin(a);
  return vec3<f32>(c * p.x - s * p.y, s * p.x + c * p.y, p.z);
}

// a hit: distance, and what it is (0 coat, 1 dark hair, 2 hoof, 3 lower leg)
struct D { d: f32, m: f32 };
fn un(a: D, d: f32, m: f32) -> D { if (d < a.d) { return D(d, m); } return a; }

// one leg from its top: hip swing, knee bend, the two lengths, its radius
fn leg(p: vec3<f32>, top: vec3<f32>, hip: f32, knee: f32, l1: f32, l2: f32, r: f32, front: bool) -> D {
  let d1 = vec3<f32>(sin(hip), -cos(hip), 0.0);
  let k = top + d1 * l1;
  var a2 = hip - knee;
  if (!front) { a2 = hip + knee * 0.8; }
  let d2 = vec3<f32>(sin(a2), -cos(a2), 0.0);
  let f = k + d2 * l2;
  let up = cone(p, top + vec3(0.0, 0.1, 0.0), k, r * 1.45, r);
  let lo = cone(p, k, f, r, r * 0.8);
  var o = D(up, 0.0);
  o = un(o, lo, 3.0);
  o = un(o, length(p - f - vec3(0.0, 0.02, 0.0)) - r * 1.05, 2.0);
  return o;
}

fn fig(i: i32, j: i32) -> vec4<f32> { return u.f[i * 5 + j]; }

// a horse in its own frame (x forward, y up), at scale 1: kind 0 stallion, 1 mare, 2 foal
fn horse(q: vec3<f32>, i: i32) -> D {
  let a = fig(i, 1); let hp = fig(i, 2); let kn = fig(i, 3); let e = fig(i, 4);
  let lf = select(1.0, 1.28, a.x > 1.5);
  let h = 0.85 * lf;
  // rearing: the body tips up about the hind hips
  let piv = vec3<f32>(-0.5, h, 0.0);
  let p = rotz(q - piv, -e.z) + piv;
  var b = ell(p - vec3(0.0, h + 0.13, 0.0), vec3(0.72, 0.33, 0.27));
  b = smin(b, ell(p - vec3(0.42, h + 0.14, 0.0), vec3(0.34, 0.33, 0.26)), 0.12);
  b = smin(b, ell(p - vec3(-0.45, h + 0.17, 0.0), vec3(0.33, 0.32, 0.28)), 0.12);
  // the neck and the heavy head, turned to look
  let nb = vec3<f32>(0.6, h + 0.27, 0.0);
  let pn = roty(p - nb, e.y) + nb;
  let n = a.z;
  let nt = nb + vec3(cos(n), sin(n), 0.0) * 0.56;
  b = smin(b, cone(pn, nb, nt, 0.2, 0.13), 0.08);
  let hn = n - 1.5;
  let he = nt + vec3(cos(hn), sin(hn), 0.0) * 0.52;
  b = smin(b, cone(pn, nt, he, 0.14, 0.095), 0.05);
  var o = D(b, 0.0);
  // the ears, and the stiff upright mane
  let ear = cone(vec3(pn.x, pn.y, abs(pn.z)), nt + vec3(-0.02, 0.06, 0.06), nt + vec3(-0.06, 0.19, 0.07), 0.035, 0.012);
  o = un(o, ear, 0.0);
  let perp = vec3<f32>(-sin(n), cos(n), 0.0);
  let mane = cone(pn, nb + perp * 0.17 + vec3(-0.04, 0.0, 0.0), nt + perp * 0.13 + vec3(-0.04, 0.0, 0.0), 0.075, 0.06);
  o = un(o, mane, 1.0);
  // the tail, swishing
  let tz = e.x * 0.35;
  o = un(o, cone(p, vec3(-0.74, h + 0.26, 0.0), vec3(-0.92, h - 0.42, tz), 0.075, 0.045), 1.0);
  // legs
  let l1 = 0.42 * lf; let l2 = 0.43 * lf;
  let side = select(-0.14, 0.14, p.z > 0.0);
  let ps = vec3<f32>(p.x, p.y, p.z);
  // left legs on +z
  var lfh = hp.x; var lfk = kn.x; var lhh = hp.z; var lhk = kn.z;
  if (p.z < 0.0) { lfh = hp.y; lfk = kn.y; lhh = hp.w; lhk = kn.w; }
  let fl = leg(ps, vec3(0.48, h, side), lfh, lfk, l1, l2, 0.07, true);
  let hl = leg(ps, vec3(-0.5, h + 0.02, side), lhh, lhk, l1, l2, 0.07, false);
  if (fl.d < o.d) { o = D(smin(o.d, fl.d, 0.06), fl.m); } else { o.d = smin(o.d, fl.d, 0.06); }
  if (hl.d < o.d) { o = D(smin(o.d, hl.d, 0.08), hl.m); } else { o.d = smin(o.d, hl.d, 0.08); }
  return o;
}

fn wolf(p: vec3<f32>, i: i32) -> D {
  let a = fig(i, 1); let hp = fig(i, 2); let kn = fig(i, 3); let e = fig(i, 4);
  let h = 0.56;
  var b = ell(p - vec3(0.0, h + 0.1, 0.0), vec3(0.5, 0.18, 0.14));
  b = smin(b, ell(p - vec3(0.3, h + 0.11, 0.0), vec3(0.24, 0.21, 0.15)), 0.08);
  let nb = vec3<f32>(0.42, h + 0.17, 0.0);
  let pn = roty(p - nb, e.y) + nb;
  let n = 0.45 + a.z;
  let nt = nb + vec3(cos(n), sin(n), 0.0) * 0.22;
  b = smin(b, cone(pn, nb, nt, 0.13, 0.1), 0.06);
  b = smin(b, ell(pn - nt - vec3(0.05, 0.0, 0.0), vec3(0.15, 0.115, 0.1)), 0.04);
  b = smin(b, cone(pn, nt + vec3(0.08, -0.03, 0.0), nt + vec3(0.31, -0.07, 0.0), 0.06, 0.03), 0.03);
  var o = D(b, 0.0);
  let ear = cone(vec3(pn.x, pn.y, abs(pn.z)), nt + vec3(-0.01, 0.07, 0.055), nt + vec3(-0.03, 0.19, 0.06), 0.04, 0.008);
  o = un(o, ear, 0.0);
  o = un(o, cone(p, vec3(-0.46, h + 0.14, 0.0), vec3(-0.86, h - 0.14 + e.x * 0.5, 0.0), 0.06, 0.085), 1.0);
  let side = select(-0.08, 0.08, p.z > 0.0);
  var fh = hp.x; var fk = kn.x; var hh = hp.z; var hk = kn.z;
  if (p.z < 0.0) { fh = hp.y; fk = kn.y; hh = hp.w; hk = kn.w; }
  let fl = leg(p, vec3(0.32, h, side), fh, fk, 0.28, 0.28, 0.042, true);
  let hl = leg(p, vec3(-0.36, h + 0.02, side), hh, hk, 0.28, 0.28, 0.045, false);
  o.d = smin(o.d, fl.d, 0.04);
  o.d = smin(o.d, hl.d, 0.05);
  return o;
}

// the fingers' marks: the clay is a little uneven, and no two exposures find it quite the same
fn clay(lp: vec3<f32>, seed: f32) -> f32 {
  let s = vec3<f32>(seed * 1.7, seed * 0.3, seed * 2.9);
  var b = (noise3(lp * 6.0 + s) - 0.5) * 0.022;
  let boil = vec3<f32>(fract(u.h[0].z * 0.137) * 40.0, 0.0, 0.0) * (1.0 - u.h[0].w);
  b += (mix(noise3(lp * 21.0 + s), noise3(lp * 21.0 + s + boil + vec3(9.0)), 0.3) - 0.5) * 0.008;
  return b;
}

fn local(p: vec3<f32>, i: i32) -> vec3<f32> {
  let f0 = fig(i, 0); let s = fig(i, 1).y;
  let d = p - vec3<f32>(f0.x, f0.y, f0.z);
  return roty(d, f0.w) / s;
}

fn figd(p: vec3<f32>, i: i32) -> D {
  let lp = local(p, i);
  let a = fig(i, 1);
  var o: D;
  if (a.x > 2.5) { o = wolf(lp, i); } else { o = horse(lp, i); }
  if (o.d < 0.06) { o.d += clay(lp, a.w); }
  o.d *= a.y;
  return o;
}

fn bound(i: i32) -> vec4<f32> {
  let f0 = fig(i, 0); let a = fig(i, 1);
  let wolfy = a.x > 2.5;
  let r = select(1.85, 1.25, wolfy) * a.y;
  let up = select(1.0, 0.55, wolfy) * a.y;
  return vec4<f32>(f0.x, f0.y + up, f0.z, r);
}

// the figure hit by a ray, and where: (t, figure)
fn trace(ro: vec3<f32>, rd: vec3<f32>, tmax: f32) -> vec2<f32> {
  var best = tmax; var hit = -1.0;
  let n = i32(u.h[3].w);
  for (var i = 0; i < 16; i++) {
    if (i >= n) { break; }
    let b = bound(i);
    let oc = ro - b.xyz;
    let bb = dot(oc, rd); let c = dot(oc, oc) - b.w * b.w;
    let disc = bb * bb - c;
    if (disc <= 0.0) { continue; }
    let sq = sqrt(disc);
    var t = max(-bb - sq, 0.0);
    let t1 = min(-bb + sq, best);
    for (var k = 0; k < 56; k++) {
      if (t > t1) { break; }
      let d = figd(ro + rd * t, i).d;
      if (d < 0.0015 * t) { best = t; hit = f32(i); break; }
      t += d * 0.9;
    }
  }
  return vec2<f32>(best, hit);
}

fn normal(p: vec3<f32>, i: i32) -> vec3<f32> {
  let e = vec2<f32>(0.004, -0.004);
  return normalize(e.xyy * figd(p + e.xyy, i).d + e.yyx * figd(p + e.yyx, i).d + e.yxy * figd(p + e.yxy, i).d + e.xxx * figd(p + e.xxx, i).d);
}

fn dusk() -> f32 { return u.h[5].x; }
fn keycol() -> vec3<f32> { return mix(vec3(1.45, 1.0, 0.66), vec3(1.15, 0.62, 0.42), dusk()); }
fn skycol(y: f32) -> vec3<f32> {
  let lo = mix(vec3(1.0, 0.72, 0.48), vec3(0.98, 0.55, 0.42), dusk());
  let mid = vec3<f32>(0.58, 0.52, 0.66);
  let hi = mix(vec3(0.28, 0.36, 0.58), vec3(0.16, 0.2, 0.4), dusk());
  return mix(mix(lo, mid, smoothstep(0.0, 0.35, y)), hi, smoothstep(0.3, 1.0, y));
}

// the figure's colour where it was hit: the coat by where on the body, the clay's own mottle
fn albedo(lp: vec3<f32>, i: i32, m: f32) -> vec3<f32> {
  let a = fig(i, 1);
  let mott = 0.94 + 0.12 * noise3(lp * 3.5 + vec3(a.w));
  if (a.x > 2.5) {
    var c = vec3<f32>(0.5, 0.47, 0.42);
    c = mix(c, vec3(0.82, 0.77, 0.66), smoothstep(0.6, 0.5, lp.y) * step(-0.5, lp.x));
    c = mix(c, vec3(0.24, 0.22, 0.21), smoothstep(0.72, 0.78, lp.y));
    if (m > 0.5) { c = mix(vec3(0.45, 0.4, 0.34), vec3(0.15, 0.13, 0.12), smoothstep(-0.7, -0.85, lp.x)); }
    return c * mott;
  }
  if (m > 2.5) { return vec3<f32>(0.2, 0.13, 0.09) * mott; }
  if (m > 1.5) { return vec3<f32>(0.1, 0.09, 0.08); }
  if (m > 0.5) { return vec3<f32>(0.13, 0.09, 0.07) * mott; }
  var coat = vec3<f32>(0.74, 0.52, 0.3);
  if (a.x < 0.5) { coat = vec3<f32>(0.64, 0.42, 0.24); }
  if (a.x > 1.5) { coat = vec3<f32>(0.8, 0.6, 0.38); }
  let lf = select(1.0, 1.28, a.x > 1.5);
  let h = 0.85 * lf;
  // pale belly and the mealy muzzle, the dark stripe down the back
  var c = mix(coat, vec3(0.92, 0.84, 0.68), smoothstep(h + 0.02, h - 0.1, lp.y) * step(h - 0.16, lp.y) * step(-0.62, lp.x) * step(lp.x, 0.62));
  let muzzle = smoothstep(0.2, 0.08, length(lp - vec3(0.6, h + 0.27, 0.0)) - 0.0) * 0.0;
  c = mix(c, vec3(0.2, 0.13, 0.08), smoothstep(0.05, 0.02, abs(lp.z)) * smoothstep(h + 0.38, h + 0.44, lp.y) * step(lp.x, 0.5));
  // legs darken toward the knee
  c = mix(c, vec3(0.3, 0.2, 0.12), smoothstep(h - 0.05, h - 0.4, lp.y) * step(lp.y, h - 0.05) * 0.8);
  return (c + muzzle) * mott;
}

fn muzzle(lp: vec3<f32>, i: i32) -> f32 {
  let a = fig(i, 1); let e = fig(i, 4);
  if (a.x > 2.5) { return 0.0; }
  let lf = select(1.0, 1.28, a.x > 1.5);
  let h = 0.85 * lf;
  let nb = vec3<f32>(0.6, h + 0.27, 0.0);
  let pn = roty(lp - nb, e.y) + nb;
  let n = a.z;
  let nt = nb + vec3(cos(n), sin(n), 0.0) * 0.56;
  let hn = n - 1.5;
  let he = nt + vec3(cos(hn), sin(hn), 0.0) * 0.52;
  return smoothstep(0.2, 0.08, length(pn - he));
}

// ground shadow of the figures (each as its body's ball) from the key lamp, and their contact shade
fn shade(p: vec3<f32>) -> f32 {
  var s = 1.0;
  let l = normalize(KEY);
  let n = i32(u.h[3].w);
  for (var i = 0; i < 16; i++) {
    if (i >= n) { break; }
    let f0 = fig(i, 0); let a = fig(i, 1);
    let wolfy = a.x > 2.5;
    let h = select(select(0.98, 1.2, a.x > 1.5), 0.66, wolfy) * a.y;
    let r = select(0.42, 0.22, wolfy) * a.y;
    let c = vec3<f32>(f0.x, f0.y + h, f0.z);
    let oc = c - p;
    let t = dot(oc, l);
    let d = length(oc - l * t);
    if (t > 0.0) { s *= mix(1.0, 0.35, smoothstep(r * 1.5, r * 0.6, d)); }
    // legs and feet: a little shade right under
    let g = length(p.xz - f0.xz);
    s *= mix(1.0, 0.7, exp(-g * g / (0.5 * a.y * a.y)));
  }
  return s;
}

// the backcloth: sky and the hills of the Khustain Nuruu, painted in brush strokes on canvas
fn cloth(x: f32, y: f32) -> vec3<f32> {
  let yy = y / 26.0;
  let streak = noise2(vec2(x * 0.05, y * 1.3)) - 0.5;
  var c = skycol(yy + streak * 0.03);
  // the sun low in the west, a painted disc with a halo of strokes
  let sun = vec2<f32>(-16.0, 5.5 - dusk() * 4.0);
  let ds = length(vec2(x, y) - sun);
  c = mix(c, vec3(1.0, 0.88, 0.6), smoothstep(2.4, 2.2, ds));
  c += vec3(0.4, 0.22, 0.1) * exp(-ds * 0.12) * 0.6;
  // long clouds, brushed sideways, lit from below by the sun gone low
  let cn = noise2(vec2(x * 0.03, y * 0.32) + vec2(3.0, 0.0)) * 0.7 + noise2(vec2(x * 0.09, y * 0.9)) * 0.3;
  let cl = smoothstep(0.5, 0.68, cn) * smoothstep(9.0, 16.0, y);
  let lit = mix(vec3(1.0, 0.7, 0.55), vec3(0.62, 0.5, 0.62), smoothstep(14.0, 34.0, y));
  c = mix(c, lit * (0.85 + 0.25 * noise2(vec2(x * 0.4, y * 2.0))), cl * 0.85);
  // the far ridge, blue-violet
  let r1 = 9.0 + 6.0 * noise2(vec2(x * 0.03, 1.0)) + 1.6 * noise2(vec2(x * 0.11, 4.0));
  if (y < r1) { c = mix(vec3(0.5, 0.47, 0.6), vec3(0.62, 0.55, 0.6), smoothstep(r1 - 4.0, r1, y)); }
  // the nearer hills: dry grass, with dark birch woods on their shaded slopes
  let r2 = 4.0 + 4.0 * noise2(vec2(x * 0.045 + 7.0, 2.0)) + 0.8 * noise2(vec2(x * 0.18, 5.0));
  if (y < r2) {
    c = mix(vec3(0.5, 0.47, 0.3), vec3(0.62, 0.56, 0.34), smoothstep(r2 - 3.0, r2, y));
    let wood = smoothstep(0.55, 0.62, noise2(vec2(x * 0.18, y * 0.5) + vec2(11.0, 0.0))) * smoothstep(r2 - 5.0, r2 - 0.8, y);
    c = mix(c, vec3(0.22, 0.27, 0.22), wood * 0.9);
  }
  c *= 1.0 + streak * 0.1;
  return c;
}

// the modelled ground: clay pressed flat by hand over the board, the thumb's smoothing strokes still in
// it, and tufts of steppe grass pinched up from it here and there
fn tuft(g: vec2<f32>) -> vec4<f32> {
  // the nearest tuft in this cell and its neighbours: (from its middle to here, its radius, its shade)
  let cell = floor(g / 1.1);
  var best = vec4<f32>(9.0, 9.0, 0.1, 0.5);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = cell + vec2(f32(i), f32(j));
      let h = hash2(c);
      if (h < 0.5) { continue; }
      let at = (c + vec2(hash2(c + vec2(3.1, 0.0)), hash2(c + vec2(0.0, 5.7)))) * 1.1;
      let o = g - at;
      if (length(o) < length(best.xy)) { best = vec4(o, 0.12 + 0.14 * hash2(c + vec2(1.3, 2.9)), h); }
    }
  }
  return best;
}

fn ground(p: vec3<f32>, t: f32, rd: vec3<f32>) -> vec3<f32> {
  let g = p.xz;
  let big = noise2(g * 0.09);
  let mid = noise2(g * 0.35 + vec2(4.0, 9.0));
  var c = mix(vec3(0.62, 0.58, 0.34), vec3(0.46, 0.5, 0.27), smoothstep(0.25, 0.75, big));
  c = mix(c, vec3(0.6, 0.47, 0.3), smoothstep(0.55, 0.85, mid) * 0.5);
  // the thumb's strokes: long, shallow, mostly one way
  let stroke = noise2(vec2(g.x * 0.6 + g.y * 0.25, g.y * 4.0 - g.x * 0.8));
  let sx = noise2(vec2((g.x + 0.05) * 0.6 + g.y * 0.25, g.y * 4.0 - (g.x + 0.05) * 0.8)) - stroke;
  let sz = noise2(vec2(g.x * 0.6 + (g.y + 0.05) * 0.25, (g.y + 0.05) * 4.0 - g.x * 0.8)) - stroke;
  var n = normalize(vec3<f32>(-sx * 1.6, 1.0, -sz * 1.6));
  // a tuft: a small pinch of darker, greener clay drawn up into blades, lit on the lamp's side
  let tf = tuft(g);
  let td = length(tf.xy);
  let inside = smoothstep(tf.z, tf.z * 0.5, td);
  let blades = noise2(vec2(atan2(tf.y, tf.x) * 2.5, td * 6.0 + tf.w * 9.0));
  let side = dot(normalize(tf.xy + vec2(1e-4)), normalize(KEY.xz));
  let tcol = mix(vec3(0.56, 0.58, 0.3), vec3(0.78, 0.72, 0.42), tf.w) * (0.8 + 0.35 * blades) * (0.9 + 0.35 * side);
  c = mix(c, tcol, inside);
  let l = normalize(KEY);
  let diff = (max(dot(n, l), 0.0) + 0.3) / 1.3;
  var sh = shade(p);
  // each tuft lit on its lamp side and throwing a short shadow behind
  let lamp = normalize(l.xz);
  let back = tuft(g + lamp * 0.14);
  sh *= mix(1.0, 0.7, smoothstep(back.z, back.z * 0.5, length(back.xy)) * (1.0 - inside));
  var col = c * (keycol() * diff * sh * 0.82 + vec3(0.28, 0.32, 0.45) * 0.55);
  col *= 1.0 + inside * 0.08;
  // the set's far edge fades into the cloth's haze
  let haze = smoothstep(16.0, CLOTH, p.z);
  col = mix(col, cloth(p.x * 1.1, 0.4) * 0.95, haze * 0.8);
  return col;
}


// the woods' edge at the back of the set, where the wolves come from: birches modelled in clay, white
// trunks scored dark, crowns pressed together from lumps. (x, z, height, seed)
const TREES = array<vec4<f32>, 12>(
  vec4(-14.0, 30.0, 6.5, 1.0), vec4(-11.5, 33.5, 8.0, 2.0), vec4(-10.0, 29.0, 5.2, 3.0),
  vec4(-7.5, 31.5, 7.0, 4.0), vec4(-1.0, 35.0, 8.5, 5.0), vec4(1.2, 31.0, 5.6, 6.0),
  vec4(3.0, 33.0, 7.4, 7.0), vec4(8.5, 29.5, 6.0, 8.0), vec4(10.5, 32.5, 8.2, 9.0),
  vec4(12.0, 29.0, 4.8, 10.0), vec4(14.5, 31.0, 7.0, 11.0), vec4(-4.5, 36.0, 7.6, 12.0));

fn tree(p: vec3<f32>, k: i32) -> D {
  let tr = TREES[k];
  let q = p - vec3(tr.x, 0.0, tr.y);
  let h = tr.z;
  let lean = vec3<f32>(sin(tr.w * 2.1) * 0.35, 0.0, 0.0);
  var o = D(cone(q, vec3(0.0), vec3(0.0, h * 0.8, 0.0) + lean, 0.2, 0.07), 0.0);
  var c = ell(q - vec3(0.0, h * 0.7, 0.0) - lean, vec3(h * 0.15, h * 0.26, h * 0.15));
  c = smin(c, ell(q - vec3(h * 0.12, h * 0.55, 0.3) - lean, vec3(h * 0.16, h * 0.18, h * 0.16)), 0.4);
  c = smin(c, ell(q - vec3(-h * 0.13, h * 0.5, -0.2) - lean, vec3(h * 0.14, h * 0.17, h * 0.15)), 0.4);
  if (c < 0.6) { c += (noise3(q * 1.4 + vec3(tr.w * 7.0)) - 0.5) * 0.5; }
  if (c < o.d) { o = D(c, 1.0); }
  return o;
}

fn treeBound(k: i32) -> vec4<f32> {
  let tr = TREES[k];
  return vec4<f32>(tr.x, tr.z * 0.55, tr.y, tr.z * 0.62);
}

fn traceTrees(ro: vec3<f32>, rd: vec3<f32>, tmax: f32) -> vec2<f32> {
  var best = tmax; var hit = -1.0;
  for (var k = 0; k < 12; k++) {
    let b = treeBound(k);
    let oc = ro - b.xyz;
    let bb = dot(oc, rd); let c = dot(oc, oc) - b.w * b.w;
    let disc = bb * bb - c;
    if (disc <= 0.0) { continue; }
    let sq = sqrt(disc);
    var t = max(-bb - sq, 0.0);
    let t1 = min(-bb + sq, best);
    for (var s = 0; s < 40; s++) {
      if (t > t1) { break; }
      let d = tree(ro + rd * t, k).d;
      if (d < 0.002 * t) { best = t; hit = f32(k); break; }
      t += d * 0.8;
    }
  }
  return vec2<f32>(best, hit);
}

fn shadeTree(p: vec3<f32>, rd: vec3<f32>, k: i32) -> vec3<f32> {
  let e = vec2<f32>(0.03, -0.03);
  let n = normalize(e.xyy * tree(p + e.xyy, k).d + e.yyx * tree(p + e.yyx, k).d + e.yxy * tree(p + e.yxy, k).d + e.xxx * tree(p + e.xxx, k).d);
  let m = tree(p, k).m;
  let tr = TREES[k];
  var alb = mix(vec3<f32>(0.42, 0.5, 0.24), vec3(0.6, 0.6, 0.26), fract(tr.w * 0.37)) * (0.8 + 0.35 * noise3(p * 2.0 + vec3(tr.w)));
  alb = mix(alb, vec3(0.62, 0.58, 0.26), smoothstep(0.6, 0.85, noise3(p * 0.9 + vec3(tr.w * 3.0))) * 0.6);
  if (m < 0.5) {
    // birch bark: white, scored with dark marks
    let mark = step(0.72, noise2(vec2(atan2(p.z - tr.y, p.x - tr.x) * 1.5, p.y * 3.0)));
    alb = mix(vec3(0.86, 0.84, 0.78), vec3(0.15, 0.13, 0.12), mark);
  }
  let l = normalize(KEY);
  let diff = (max(dot(n, l), 0.0) + 0.3) / 1.3;
  let sky = vec3<f32>(0.3, 0.36, 0.52) * (0.55 + 0.45 * n.y);
  return alb * (keycol() * diff * 0.9 + sky * 0.7);
}

fn shadeFigure(p: vec3<f32>, rd: vec3<f32>, i: i32) -> vec3<f32> {
  let d = figd(p, i);
  let n = normal(p, i);
  let lp = local(p, i);
  var alb = albedo(lp, i, d.m);
  alb = mix(alb, vec3(0.88, 0.8, 0.66), muzzle(lp, i));
  let l = normalize(KEY);
  // clay: soft wrapped light, a dull sheen where fingers left it smooth
  let diff = (max(dot(n, l), 0.0) + 0.3) / 1.3;
  let hv = normalize(l - rd);
  let spec = pow(max(dot(n, hv), 0.0), 18.0) * 0.12;
  let sky = vec3<f32>(0.3, 0.36, 0.52) * (0.55 + 0.45 * n.y);
  let bounce = vec3<f32>(0.3, 0.24, 0.12) * max(-n.y, 0.0) * 0.6;
  let a = fig(i, 1);
  let lf = select(1.0, 1.28, a.x > 1.5);
  let ao = mix(0.55, 1.0, smoothstep(0.0, 0.8 * lf, lp.y));
  // one lamp behind, for the rim the studio gave its puppets
  let rim = pow(1.0 - max(dot(n, -rd), 0.0), 3.0) * 0.35 * max(dot(n, normalize(vec3(0.5, 0.6, 1.0))), 0.0);
  return alb * (keycol() * diff + sky * 0.75 + bounce) * ao + keycol() * spec + vec3(1.0, 0.75, 0.55) * rim;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.h[0].xy;
  let eye = u.h[1].xyz; let tanv = u.h[1].w;
  let fwd = u.h[2].xyz; let aspect = u.h[2].w;
  let right = u.h[3].xyz; let up = u.h[4].xyz;
  let x = (i.uv.x * 2.0 - 1.0) * tanv * aspect;
  let y = (1.0 - i.uv.y * 2.0) * tanv;
  let rd = normalize(fwd + right * x + up * y);
  // the ground, or past it the backcloth
  var tg = 1e4;
  if (rd.y < 0.0) { tg = -eye.y / rd.y; }
  let tc = (CLOTH - eye.z) / max(rd.z, 1e-4);
  let tmax = min(tg, tc);
  let wood = traceTrees(eye, rd, tmax);
  let hit = trace(eye, rd, wood.x);
  var col: vec3<f32>;
  var t = tmax;
  if (hit.y < 0.0 && wood.y >= 0.0) {
    t = wood.x;
    col = shadeTree(eye + rd * t, rd, i32(wood.y));
    col = mix(col, cloth(0.0, 0.8), smoothstep(22.0, 70.0, t) * 0.45);
  } else if (hit.y >= 0.0) {
    t = hit.x;
    col = shadeFigure(eye + rd * t, rd, i32(hit.y));
    // far figures sink into the evening haze too
    col = mix(col, cloth(0.0, 0.8), smoothstep(22.0, 60.0, t) * 0.5);
  } else if (tg < tc) {
    col = ground(eye + rd * tg, tg, rd);
  } else {
    let p = eye + rd * tc;
    col = cloth(p.x, p.y);
    t = 90.0;
  }
  return vec4<f32>(col, clamp(t / 100.0, 0.0, 1.0));
}
