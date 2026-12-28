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

const CLOTH: f32 = 52.0;
// the low sun, from the left and behind the herd: its light rakes across the set
const KEY: vec3<f32> = vec3<f32>(-0.8, 0.3, 0.55);
const FILL: vec3<f32> = vec3<f32>(0.2, 0.24, 0.4);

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

// the sculptor's hand on figure i: two fixed quirks of its own (s.x, s.y), and the small error of this
// exposure (s.z), for no figure was quite the same shape twice
fn quirks(i: i32) -> vec3<f32> {
  let a = fig(i, 1);
  return vec3<f32>(hash2(vec2(a.w, 1.0)) - 0.5, hash2(vec2(a.w, 2.0)) - 0.5, fig(i, 4).w - 0.5);
}

// how tall a horse stands at the withers, in its own frame: short-legged, the foal leggier
fn lift(kind: f32) -> f32 { return select(1.0, 1.25, kind > 1.5); }

// a horse in its own frame (x forward, y up), at scale 1: kind 0 stallion, 1 mare, 2 foal. A takhi is
// stout: a round barrel and hanging belly, a short thick neck, a heavy head, and a mane that stands up
// like a brush
fn horse(q: vec3<f32>, i: i32) -> D {
  let a = fig(i, 1); let hp = fig(i, 2); let kn = fig(i, 3); let e = fig(i, 4);
  let s = quirks(i);
  let lf = lift(a.x);
  let h = 0.72 * lf;
  // rearing: the body tips up about the hind hips
  let piv = vec3<f32>(-0.5, h, 0.0);
  let p = rotz(q - piv, -e.z) + piv;
  var b = ell(p - vec3(0.0, h + 0.14, s.y * 0.04), vec3(0.7 + s.x * 0.06 + s.z * 0.03, 0.36, 0.33 + s.y * 0.03));
  b = smin(b, ell(p - vec3(0.02, h - 0.02 + s.z * 0.02, 0.0), vec3(0.5, 0.3, 0.34 + s.x * 0.03)), 0.16);
  b = smin(b, ell(p - vec3(0.44, h + 0.18, 0.0), vec3(0.34, 0.37, 0.3)), 0.14);
  b = smin(b, ell(p - vec3(-0.46, h + 0.21, s.x * 0.03), vec3(0.37, 0.36, 0.34)), 0.14);
  // the neck and the heavy head, turned to look
  let nb = vec3<f32>(0.6, h + 0.3, 0.0);
  let pn = roty(p - nb, e.y) + nb;
  let n = a.z;
  let dn = vec3<f32>(cos(n), sin(n), 0.0);
  let nt = nb + dn * 0.5;
  b = smin(b, cone(pn, nb - dn * 0.08, nt, 0.25 + s.z * 0.015, 0.16), 0.1);
  let hn = n - 1.5;
  let dh = vec3<f32>(cos(hn), sin(hn), 0.0);
  let he = nt + dh * 0.48;
  b = smin(b, cone(pn, nt, he, 0.18, 0.125 + s.y * 0.01), 0.06);
  b = smin(b, ell(pn - nt - dh * 0.12, vec3(0.18, 0.18, 0.15)), 0.05);
  b = smin(b, ell(pn - he + dh * 0.04, vec3(0.13, 0.12, 0.12)), 0.05);
  var o = D(b, 0.0);
  // the ears, and the stiff upright mane: a slab of clay pressed on and combed with a tool
  let ear = cone(vec3(pn.x, pn.y, abs(pn.z)), nt + vec3(-0.03, 0.08, 0.07), nt + vec3(-0.07, 0.22, 0.08), 0.04, 0.014);
  o = un(o, ear, 0.0);
  let perp = vec3<f32>(-sin(n), cos(n), 0.0);
  let mq = pn - (nb + dn * 0.24 + perp * 0.19);
  let ma = dot(mq, dn);
  var mane = ell(vec3(ma, dot(mq, perp), mq.z), vec3(0.34, 0.12, 0.045));
  mane += abs(sin(ma * 70.0 + s.x * 9.0)) * 0.007;
  o = un(o, mane, 1.0);
  // the tail, swishing
  let tz = e.x * 0.35;
  o = un(o, cone(p, vec3(-0.8, h + 0.28, 0.0), vec3(-0.96, h - 0.4, tz), 0.08, 0.05), 1.0);
  // legs: short and thick
  let l1 = 0.34 * lf; let l2 = 0.36 * lf;
  let side = select(-0.16, 0.16, p.z > 0.0);
  // left legs on +z
  var lfh = hp.x; var lfk = kn.x; var lhh = hp.z; var lhk = kn.z;
  if (p.z < 0.0) { lfh = hp.y; lfk = kn.y; lhh = hp.w; lhk = kn.w; }
  let fl = leg(p, vec3(0.48, h, side), lfh, lfk, l1, l2, 0.085, true);
  let hl = leg(p, vec3(-0.5, h + 0.02, side), lhh, lhk, l1, l2, 0.088, false);
  if (fl.d < o.d) { o = D(smin(o.d, fl.d, 0.07), fl.m); } else { o.d = smin(o.d, fl.d, 0.07); }
  if (hl.d < o.d) { o = D(smin(o.d, hl.d, 0.09), hl.m); } else { o.d = smin(o.d, hl.d, 0.09); }
  return o;
}

// a wolf: deep in the chest, a ruff over the shoulders, a long head, a heavy tail
fn wolf(p: vec3<f32>, i: i32) -> D {
  let a = fig(i, 1); let hp = fig(i, 2); let kn = fig(i, 3); let e = fig(i, 4);
  let s = quirks(i);
  let h = 0.56;
  var b = ell(p - vec3(-0.06, h + 0.1, 0.0), vec3(0.5 + s.z * 0.03, 0.2, 0.16 + s.x * 0.02));
  b = smin(b, ell(p - vec3(0.26, h + 0.12, s.y * 0.02), vec3(0.28, 0.26, 0.2)), 0.1);
  b = smin(b, ell(p - vec3(0.16, h + 0.22, 0.0), vec3(0.24, 0.08, 0.12)), 0.08);
  let nb = vec3<f32>(0.42, h + 0.2, 0.0);
  let pn = roty(p - nb, e.y) + nb;
  let n = 0.2 + a.z;
  let nt = nb + vec3(cos(n), sin(n), 0.0) * 0.24;
  b = smin(b, cone(pn, nb, nt, 0.17, 0.12), 0.07);
  b = smin(b, ell(pn - nt - vec3(0.05, 0.0, 0.0), vec3(0.17, 0.13, 0.12 + s.z * 0.01)), 0.05);
  b = smin(b, cone(pn, nt + vec3(0.08, -0.03, 0.0), nt + vec3(0.34, -0.08, 0.0), 0.07, 0.035), 0.03);
  var o = D(b, 0.0);
  let ear = cone(vec3(pn.x, pn.y, abs(pn.z)), nt + vec3(-0.01, 0.08, 0.06), nt + vec3(-0.04, 0.22, 0.07), 0.05, 0.01);
  o = un(o, ear, 0.0);
  o = un(o, cone(p, vec3(-0.5, h + 0.14, 0.0), vec3(-0.92, h - 0.16 + e.x * 0.5, 0.0), 0.07, 0.1), 1.0);
  let side = select(-0.09, 0.09, p.z > 0.0);
  var fh = hp.x; var fk = kn.x; var hh = hp.z; var hk = kn.z;
  if (p.z < 0.0) { fh = hp.y; fk = kn.y; hh = hp.w; hk = kn.w; }
  let fl = leg(p, vec3(0.32, h, side), fh, fk, 0.28, 0.28, 0.05, true);
  let hl = leg(p, vec3(-0.38, h + 0.02, side), hh, hk, 0.28, 0.28, 0.054, false);
  o.d = smin(o.d, fl.d, 0.05);
  o.d = smin(o.d, hl.d, 0.06);
  return o;
}

// the fingers' marks, in the clay's shape and not painted on: the lumpy mass, lumps pressed on, thumb
// dents and the scrape of a tool, and a surface no two exposures find quite the same. marks() is where the
// lumps (x) and the dents (y) are, for the shading too.
fn marks(lp: vec3<f32>, seed: f32) -> vec2<f32> {
  let s = vec3<f32>(seed * 1.7, seed * 0.3, seed * 2.9);
  let boil = vec3<f32>(fract(u.h[0].z * 0.137) * 3.0, 0.0, 0.0) * (1.0 - u.h[0].w);
  let lump = smoothstep(0.55, 0.85, noise3(lp * 3.4 + s.yzx + boil * 0.3));
  let dent = smoothstep(0.55, 0.8, noise3(lp * 4.0 + s.zxy + boil * 0.2));
  return vec2<f32>(lump, dent);
}
fn clay(lp: vec3<f32>, seed: f32) -> f32 {
  let s = vec3<f32>(seed * 1.7, seed * 0.3, seed * 2.9);
  var b = (noise3(lp * 2.2 + s) - 0.5) * 0.08;
  let m = marks(lp, seed);
  b += m.y * 0.04 - m.x * 0.04;
  let boil = vec3<f32>(fract(u.h[0].z * 0.137) * 40.0, 0.0, 0.0) * (1.0 - u.h[0].w);
  b += (mix(noise3(lp * 5.5 + s + vec3(5.0)), noise3(lp * 5.5 + s + boil), 0.5) - 0.5) * 0.03;
  let sc = sin(dot(lp, vec3(12.0, 4.0, 7.0)) + noise3(lp * 2.0 + s) * 6.0);
  b += smoothstep(0.7, 1.0, sc) * 0.014;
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
  if (o.d < 0.16) { o.d += clay(lp, a.w); }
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
    for (var k = 0; k < 80; k++) {
      if (t > t1) { break; }
      let d = figd(ro + rd * t, i).d;
      if (d < 0.0015 * t) { best = t; hit = f32(i); break; }
      t += d * 0.6;
    }
  }
  return vec2<f32>(best, hit);
}

fn normal(p: vec3<f32>, i: i32) -> vec3<f32> {
  let e = vec2<f32>(0.01, -0.01);
  return normalize(e.xyy * figd(p + e.xyy, i).d + e.yyx * figd(p + e.yyx, i).d + e.yxy * figd(p + e.yxy, i).d + e.xxx * figd(p + e.xxx, i).d);
}

fn dusk() -> f32 { return u.h[5].x; }
fn keycol() -> vec3<f32> { return mix(vec3(1.8, 1.12, 0.62), vec3(1.5, 0.74, 0.38), dusk()); }
fn skycol(y: f32) -> vec3<f32> {
  let lo = mix(vec3(1.05, 0.74, 0.44), vec3(1.0, 0.56, 0.36), dusk());
  let mid = vec3<f32>(0.56, 0.46, 0.6);
  let hi = mix(vec3(0.24, 0.3, 0.52), vec3(0.13, 0.16, 0.34), dusk());
  return mix(mix(lo, mid, smoothstep(0.3, 0.6, y)), hi, smoothstep(0.55, 1.1, y));
}
// light from the lamp: hardly wrapped, for a low sun
fn wrap(n: vec3<f32>, l: vec3<f32>) -> f32 { return (max(dot(n, l), 0.0) + 0.12) / 1.12; }

// the figure's colour where it was hit: the coat by where on the body, the clay's own mottle
fn albedo(lp: vec3<f32>, i: i32, m: f32) -> vec3<f32> {
  let a = fig(i, 1);
  let mott = 0.88 + 0.22 * noise3(lp * 2.6 + vec3(a.w * 1.7, a.w * 0.3, a.w * 2.9));
  if (a.x > 2.5) {
    // grey-brown, a dark saddle down the back, the throat and belly pale
    var c = vec3<f32>(0.48, 0.43, 0.36);
    c = mix(c, vec3(0.72, 0.65, 0.52), smoothstep(0.62, 0.5, lp.y) * step(-0.5, lp.x));
    c = mix(c, vec3(0.2, 0.18, 0.16), smoothstep(0.72, 0.8, lp.y) * step(lp.x, 0.4));
    if (m > 0.5) { c = mix(vec3(0.3, 0.27, 0.23), vec3(0.08, 0.07, 0.07), smoothstep(-0.7, -0.9, lp.x)); }
    return c * mott;
  }
  if (m > 2.5) { return vec3<f32>(0.17, 0.11, 0.08) * mott; }
  if (m > 1.5) { return vec3<f32>(0.08, 0.07, 0.06); }
  if (m > 0.5) { return vec3<f32>(0.11, 0.08, 0.06) * mott; }
  var coat = vec3<f32>(0.74, 0.52, 0.3);
  if (a.x < 0.5) { coat = vec3<f32>(0.62, 0.4, 0.22); }
  if (a.x > 1.5) { coat = vec3<f32>(0.8, 0.6, 0.38); }
  let h = 0.72 * lift(a.x);
  // pale belly, the dark stripe down the back
  var c = mix(coat, vec3(0.9, 0.82, 0.66), smoothstep(h + 0.04, h - 0.12, lp.y) * step(h - 0.2, lp.y) * step(-0.62, lp.x) * step(lp.x, 0.62));
  c = mix(c, vec3(0.2, 0.13, 0.08), smoothstep(0.06, 0.03, abs(lp.z)) * smoothstep(h + 0.42, h + 0.48, lp.y) * step(lp.x, 0.5));
  // legs darken toward the knee
  c = mix(c, vec3(0.26, 0.17, 0.1), smoothstep(h - 0.05, h - 0.4, lp.y) * step(lp.y, h - 0.05) * 0.85);
  return c * mott;
}

// the takhi's pale, mealy muzzle
fn muzzle(lp: vec3<f32>, i: i32) -> f32 {
  let a = fig(i, 1); let e = fig(i, 4);
  if (a.x > 2.5) { return 0.0; }
  let h = 0.72 * lift(a.x);
  let nb = vec3<f32>(0.6, h + 0.3, 0.0);
  let pn = roty(lp - nb, e.y) + nb;
  let n = a.z;
  let nt = nb + vec3(cos(n), sin(n), 0.0) * 0.5;
  let hn = n - 1.5;
  let he = nt + vec3(cos(hn), sin(hn), 0.0) * 0.48;
  return smoothstep(0.2, 0.08, length(pn - he));
}

// the distance from v to the segment a..b
fn seg(v: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let ba = b - a;
  let h = clamp(dot(v - a, ba) / max(dot(ba, ba), 1e-6), 0.0, 1.0);
  return length(v - a - ba * h);
}

// the figures' long evening shadows on the ground: each body as a lozenge of clay held up at its height,
// the neck and head as a ball, each pair of legs as a stick, all thrown away from the low sun
fn shade(p: vec3<f32>) -> f32 {
  var s = 1.0;
  let l = normalize(KEY);
  let ul = normalize(l.xz);
  let across = vec2<f32>(-ul.y, ul.x);
  let tane = l.y / length(l.xz);
  let n = i32(u.h[3].w);
  for (var i = 0; i < 16; i++) {
    if (i >= n) { break; }
    let f0 = fig(i, 0); let a = fig(i, 1);
    let wolfy = a.x > 2.5;
    let sc = a.y;
    let lf = lift(a.x);
    let fwd = vec2<f32>(cos(f0.w), sin(f0.w));
    let hb = select(0.72 * lf + 0.12, 0.66, wolfy) * sc;
    let half = select(0.5, 0.4, wolfy) * sc;
    let r = select(0.36, 0.2, wolfy) * sc;
    // the ground under a point at height y, along the sun's ray
    let drop = ul * (hb / tane);
    let c0 = f0.xz - drop;
    // squeeze the ground along the sun's direction, so the stretched shadow is round again
    let v = p.xz - c0;
    let w = vec2<f32>(dot(v, ul) * l.y, dot(v, across));
    let fa = vec2<f32>(dot(fwd, ul) * l.y, dot(fwd, across)) * half;
    var d = seg(w, fa, -fa);
    if (!wolfy) {
      let hd = f0.xz + fwd * 0.95 * sc - ul * ((hb + 0.4 * sc) / tane) - c0;
      d = min(d, length(vec2<f32>(dot(hd, ul) * l.y, dot(hd, across)) - w) + r * 0.4);
    }
    s *= mix(1.0, 0.3, smoothstep(r * 1.15, r * 0.75, d));
    // legs: two sticks from the hooves to under the body
    let leg = ul * (hb * 0.8 / tane);
    let fr = f0.xz + fwd * half * 0.9; let bk = f0.xz - fwd * half * 0.9;
    let dl = min(seg(p.xz, fr, fr - leg), seg(p.xz, bk, bk - leg));
    s *= mix(1.0, 0.45, smoothstep(0.14 * sc, 0.06 * sc, dl));
    // and right under, the shade where it stands
    let g = length(p.xz - f0.xz);
    s *= mix(1.0, 0.7, exp(-g * g / (0.4 * sc * sc)));
  }
  return s;
}

// the backcloth: the sky going to evening, painted in brush strokes on canvas, the farthest range low
// along its foot, the sun about to go behind the hills
fn cloth(x: f32, y: f32) -> vec3<f32> {
  let yy = y / 26.0;
  let streak = noise2(vec2(x * 0.05, y * 1.3)) - 0.5;
  var c = skycol(yy + streak * 0.03);
  let sun = vec2<f32>(-12.0, 13.0 - dusk() * 4.0);
  let ds = length(vec2(x, y) - sun);
  c = mix(c, vec3(1.0, 0.5, 0.2), smoothstep(2.2, 2.0, ds));
  c += vec3(0.5, 0.18, 0.04) * exp(-ds * 0.1) * 0.7;
  let cn = noise2(vec2(x * 0.03, y * 0.32) + vec2(3.0, 0.0)) * 0.7 + noise2(vec2(x * 0.09, y * 0.9)) * 0.3;
  let cl = smoothstep(0.5, 0.68, cn) * smoothstep(12.0, 18.0, y);
  let lit = mix(vec3(1.0, 0.62, 0.42), vec3(0.5, 0.4, 0.55), smoothstep(16.0, 34.0, y));
  c = mix(c, lit * (0.85 + 0.25 * noise2(vec2(x * 0.4, y * 2.0))), cl * 0.85);
  let r1 = 10.0 + 4.0 * noise2(vec2(x * 0.03, 1.0)) + 1.2 * noise2(vec2(x * 0.11, 4.0));
  if (y < r1) { c = mix(vec3(0.38, 0.34, 0.5), vec3(0.52, 0.42, 0.52), smoothstep(r1 - 4.0, r1, y)); }
  c *= 1.0 + streak * 0.1;
  return c;
}

// the hills: three flats of board cut to the line of the steppe's low, rounded hills and painted, stood one
// behind another before the backcloth, each paler and bluer with distance. The nearest dips into a fold
// where the birches stand.
fn flatZ(k: i32) -> f32 { return 33.0 + f32(k) * 6.0; }
fn flatTop(k: i32, x: f32) -> f32 {
  let fk = f32(k);
  let n = noise2(vec2(x * (0.13 - fk * 0.03) + fk * 13.0, fk));
  var y = 0.9 + fk * 2.4 + (3.2 + fk * 1.4) * n * n * (3.0 - 2.0 * n);
  if (k == 0) { y = max(y - 1.8 * exp(-(x + 9.5) * (x + 9.5) / 24.0), 0.5); }
  return y;
}
fn flat(k: i32, x: f32, y: f32) -> vec3<f32> {
  let fk = f32(k);
  let top = flatTop(k, x);
  let slope = (flatTop(k, x + 1.0) - flatTop(k, x - 1.0)) * 1.6;
  let base = mix(vec3(0.42, 0.38, 0.18), vec3(0.44, 0.38, 0.46), fk / 2.0);
  let litc = mix(vec3(0.92, 0.7, 0.36), vec3(0.78, 0.58, 0.5), fk / 2.0);
  // painted round: the crest and the slopes facing the sun (left) lit, the foot in shade
  let up = smoothstep(0.0, top, y);
  let lit = clamp(0.35 + slope * 0.8, 0.0, 1.0) * up * up;
  var c = mix(base * (0.7 + 0.4 * up), litc, lit * 0.8);
  // the brush's dabs of dry grass
  c *= 0.93 + 0.14 * noise2(vec2(x * 2.2, y * 3.0 + fk * 9.0));
  return c;
}

// the modelled ground: clay pressed flat by hand over the board, the thumb's smoothing strokes still in
// it, tufts of steppe grass pinched up from it and stones pressed into it
fn tuft(g: vec2<f32>) -> vec4<f32> {
  // the nearest tuft in this cell and its neighbours: (from its middle to here, its radius, its shade)
  let cell = floor(g / 0.9);
  var best = vec4<f32>(9.0, 9.0, 0.1, 0.5);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = cell + vec2(f32(i), f32(j));
      let h = hash2(c);
      if (h < 0.3) { continue; }
      let at = (c + vec2(hash2(c + vec2(3.1, 0.0)), hash2(c + vec2(0.0, 5.7)))) * 0.9;
      let o = g - at;
      if (length(o) < length(best.xy)) { best = vec4(o, 0.12 + 0.15 * hash2(c + vec2(1.3, 2.9)), h); }
    }
  }
  return best;
}

// the nearest stone (from its middle to here, its radius) and the shadow the stones throw here
fn stone(g: vec2<f32>, ul: vec2<f32>, tane: f32) -> vec4<f32> {
  let cell = floor(g / 2.3);
  var best = vec4<f32>(9.0, 9.0, 0.0, 1.0);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let c = cell + vec2(f32(i), f32(j));
      if (hash2(c + vec2(8.3, 1.1)) > 0.25) { continue; }
      let at = (c + vec2(hash2(c + vec2(2.2, 0.4)), hash2(c + vec2(0.7, 6.1)))) * 2.3;
      let r = 0.1 + 0.2 * hash2(c + vec2(4.4, 4.4));
      let o = g - at;
      if (length(o) - r < length(best.xy) - best.z) { best = vec4(o, r, best.w); }
      // its shadow: a squeezed disc thrown away from the sun
      let v = o + ul * (r * 0.6 / tane);
      let w = vec2<f32>(dot(v, ul) * tane * 0.9, dot(v, vec2(-ul.y, ul.x)));
      best.w *= mix(1.0, 0.45, smoothstep(r, r * 0.6, length(w)));
    }
  }
  return best;
}

fn ground(p: vec3<f32>, t: f32, rd: vec3<f32>) -> vec3<f32> {
  let g = p.xz;
  let big = noise2(g * 0.09);
  let mid = noise2(g * 0.35 + vec2(4.0, 9.0));
  var c = mix(vec3(0.64, 0.6, 0.32), vec3(0.46, 0.52, 0.26), smoothstep(0.25, 0.75, big));
  // the grass's grain, combed one way by the modeller's tool
  c *= 0.88 + 0.24 * noise2(vec2(g.x * 7.0 + g.y * 2.0, g.y * 1.2));
  c = mix(c, vec3(0.6, 0.47, 0.3), smoothstep(0.55, 0.85, mid) * 0.5);
  // the thumb's strokes: long, shallow, mostly one way
  let stroke = noise2(vec2(g.x * 0.6 + g.y * 0.25, g.y * 4.0 - g.x * 0.8));
  let sx = noise2(vec2((g.x + 0.05) * 0.6 + g.y * 0.25, g.y * 4.0 - (g.x + 0.05) * 0.8)) - stroke;
  let sz = noise2(vec2(g.x * 0.6 + (g.y + 0.05) * 0.25, (g.y + 0.05) * 4.0 - g.x * 0.8)) - stroke;
  var n = normalize(vec3<f32>(-sx * 0.6, 1.0, -sz * 0.6));
  let l = normalize(KEY);
  let ul = normalize(l.xz);
  let tane = l.y / length(l.xz);
  // a tuft: a small pinch of darker, greener clay drawn up into blades, lit on the sun's side; nearer the
  // lens, big tussocks too (the same, at twice the size)
  let fg = smoothstep(u.h[6].y - 2.5, u.h[6].y - 7.0, g.y);
  var tf = tuft(g);
  let tb = tuft(g * 0.5 + vec2(31.0, 17.0));
  if (fg > 0.0 && tb.w > 1.0 - 0.75 * fg && length(tb.xy) * 2.0 < tb.z * 2.4) {
    tf = vec4<f32>(tb.xy * 2.0, tb.z * 2.0, tb.w);
  }
  let td = length(tf.xy);
  let ang = atan2(tf.y, tf.x);
  let blade = abs(sin(ang * 4.0 + tf.w * 30.0 + noise2(vec2(ang * 2.0, tf.w * 9.0)) * 4.0));
  let rr = tf.z * mix(0.4, 1.2, blade);
  let inside = smoothstep(rr, rr * 0.75, td);
  let side = dot(normalize(tf.xy + vec2(1e-4)), ul);
  let tip = smoothstep(0.2, 1.0, td / rr);
  let tcol = mix(vec3(0.34, 0.4, 0.18), mix(vec3(0.7, 0.68, 0.32), vec3(0.95, 0.82, 0.46), tf.w), tip) * (0.75 + 0.6 * max(side, 0.0) * tip);
  c = mix(c, tcol, inside);
  // a stone: grey, rounded, lit on one side
  var st = stone(g, ul, tane);
  let sb = stone(g * 0.55 + vec2(7.0, 3.0), ul, tane);
  if (fg > 0.0 && sb.z > 0.0) {
    let big = vec4<f32>(sb.xy / 0.55, sb.z / 0.55 * fg, sb.w);
    if (length(big.xy) - big.z < length(st.xy) - st.z) { st = vec4(big.xy, big.z, st.w * big.w); } else { st.w *= big.w; }
  }
  let sd = length(st.xy);
  let onst = step(0.01, st.z) * (1.0 - smoothstep(st.z * 0.85, st.z, sd));
  if (onst > 0.0) {
    let hgt = sqrt(max(st.z * st.z - sd * sd, 0.0));
    n = normalize(mix(n, normalize(vec3(st.x, hgt + 0.02, st.y)), onst));
    c = mix(c, vec3(0.56, 0.54, 0.5) * (0.85 + 0.3 * noise2(g * 9.0)), onst);
  }
  var sh = shade(p) * mix(st.w, 1.0, onst);
  // each tuft throws a short shadow behind
  let back = tuft(g + ul * 0.3);
  sh *= mix(1.0, 0.72, smoothstep(back.z, back.z * 0.5, length(back.xy)) * (1.0 - inside));
  var col = c * (keycol() * wrap(n, l) * sh * 1.15 + FILL * 0.6);
  col *= 1.0 + inside * 0.08;
  // the set's lamp falls off toward its edges
  let rim = length((g - u.h[6].xy) * vec2(1.0, 0.75));
  col *= mix(1.0, 0.5, smoothstep(11.0, 24.0, rim));
  // and far back, the ground goes into the evening's haze before the hills
  let haze = smoothstep(14.0, 33.0, p.z);
  col = mix(col, vec3(0.4, 0.34, 0.22), haze * 0.7);
  return col;
}


// the birches in the fold of the hill, where the wolves come from: three small clumps modelled in clay,
// white trunks scored dark, round crowns pressed together from lumps. (x, z, height, seed)
const TREES = array<vec4<f32>, 9>(
  vec4(-13.8, 30.6, 4.2, 1.0), vec4(-12.9, 31.4, 5.0, 2.0), vec4(-12.2, 30.2, 3.6, 3.0),
  vec4(-10.0, 31.8, 4.8, 4.0), vec4(-9.1, 32.4, 5.4, 5.0), vec4(-8.6, 31.3, 3.9, 6.0),
  vec4(-6.4, 30.4, 3.8, 7.0), vec4(-5.6, 31.0, 4.4, 8.0), vec4(-15.2, 32.2, 4.6, 9.0));

fn tree(p: vec3<f32>, k: i32) -> D {
  let tr = TREES[k];
  let q = p - vec3(tr.x, 0.0, tr.y);
  let h = tr.z;
  let lean = vec3<f32>(sin(tr.w * 2.1) * 0.4, 0.0, cos(tr.w * 1.3) * 0.2);
  var o = D(cone(q, vec3(0.0), vec3(0.0, h * 0.8, 0.0) + lean, 0.1, 0.04), 0.0);
  let cc = q - vec3(0.0, h * 0.68, 0.0) - lean;
  var c = ell(cc, vec3(h * 0.22, h * 0.2, h * 0.21));
  c = smin(c, ell(cc - vec3(h * 0.16, -h * 0.06, h * 0.05), vec3(h * 0.15, h * 0.13, h * 0.14)), 0.3);
  c = smin(c, ell(cc - vec3(-h * 0.14, -h * 0.1, -h * 0.06), vec3(h * 0.14, h * 0.12, h * 0.13)), 0.3);
  if (c < 0.5) { c += (noise3(q * 1.8 + vec3(tr.w * 7.0)) - 0.5) * 0.35; }
  if (c < o.d) { o = D(c, 1.0); }
  return o;
}

fn treeBound(k: i32) -> vec4<f32> {
  let tr = TREES[k];
  return vec4<f32>(tr.x, tr.z * 0.5, tr.y, tr.z * 0.62);
}

fn traceTrees(ro: vec3<f32>, rd: vec3<f32>, tmax: f32) -> vec2<f32> {
  var best = tmax; var hit = -1.0;
  for (var k = 0; k < 9; k++) {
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
  var alb = mix(vec3<f32>(0.5, 0.52, 0.24), vec3(0.7, 0.6, 0.26), fract(tr.w * 0.37)) * (0.8 + 0.35 * noise3(p * 2.0 + vec3(tr.w)));
  alb = mix(alb, vec3(0.7, 0.56, 0.24), smoothstep(0.6, 0.85, noise3(p * 0.9 + vec3(tr.w * 3.0))) * 0.6);
  if (m < 0.5) {
    // birch bark: white, scored with dark marks
    let mark = step(0.72, noise2(vec2(atan2(p.z - tr.y, p.x - tr.x) * 1.5, p.y * 3.0)));
    alb = mix(vec3(0.86, 0.84, 0.78), vec3(0.15, 0.13, 0.12), mark);
  }
  let l = normalize(KEY);
  let sky = FILL * (0.55 + 0.45 * n.y);
  return alb * (keycol() * wrap(n, l) * 0.9 + sky * 0.8);
}

fn shadeFigure(p: vec3<f32>, rd: vec3<f32>, i: i32) -> vec3<f32> {
  let d = figd(p, i);
  let n = normal(p, i);
  let lp = local(p, i);
  var alb = albedo(lp, i, d.m);
  // the clay darker down in the dents, a little lighter on the lumps pressed on
  let mk = marks(lp, fig(i, 1).w);
  alb *= (1.0 - 0.32 * mk.y) * (1.0 + 0.14 * mk.x);
  alb = mix(alb, vec3(0.86, 0.78, 0.64), muzzle(lp, i));
  let l = normalize(KEY);
  // clay: a dull sheen where fingers left it smooth
  let diff = wrap(n, l);
  let hv = normalize(l - rd);
  let spec = pow(max(dot(n, hv), 0.0), 18.0) * 0.1;
  let sky = FILL * (0.55 + 0.45 * n.y);
  let bounce = vec3<f32>(0.34, 0.24, 0.12) * max(-n.y, 0.0) * 0.5;
  let a = fig(i, 1);
  let ao = mix(0.5, 1.0, smoothstep(0.0, 0.72 * lift(a.x), lp.y));
  // the sun skimming the edges turned toward it, along the backs
  let e1 = 1.0 - max(dot(n, -rd), 0.0);
  let edge = e1 * e1;
  var rimk = 0.45;
  var fillk = 0.8;
  if (a.x > 2.5) { rimk = 1.1; fillk = 1.3; }
  let rim = edge * rimk * smoothstep(-0.2, 0.6, dot(n, l)) * smoothstep(-0.2, 0.5, n.y);
  return alb * (keycol() * diff + sky * fillk + bounce) * ao * (1.0 - 0.25 * mk.y) + keycol() * (spec + rim * 0.5);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.h[0].xy;
  let eye = u.h[1].xyz; let tanv = u.h[1].w;
  let fwd = u.h[2].xyz; let aspect = u.h[2].w;
  let right = u.h[3].xyz; let up = u.h[4].xyz;
  let x = (i.uv.x * 2.0 - 1.0) * tanv * aspect;
  let y = (1.0 - i.uv.y * 2.0) * tanv;
  let rd = normalize(fwd + right * x + up * y);
  // the ground, or past it the hill flats, or past them the backcloth
  var tg = 1e4;
  if (rd.y < 0.0) { tg = -eye.y / rd.y; }
  let tc = (CLOTH - eye.z) / max(rd.z, 1e-4);
  var tf = 1e4; var fk = -1;
  for (var k = 0; k < 3; k++) {
    let t = (flatZ(k) - eye.z) / max(rd.z, 1e-4);
    let fp = eye + rd * t;
    if (fp.y >= 0.0 && fp.y < flatTop(k, fp.x)) { tf = t; fk = k; break; }
  }
  let tmax = min(min(tg, tc), tf);
  let wood = traceTrees(eye, rd, tmax);
  let hit = trace(eye, rd, wood.x);
  var col: vec3<f32>;
  var t = tmax;
  if (hit.y < 0.0 && wood.y >= 0.0) {
    t = wood.x;
    col = shadeTree(eye + rd * t, rd, i32(wood.y));
    col = mix(col, flat(1, 0.0, 2.0), smoothstep(22.0, 70.0, t) * 0.45);
  } else if (hit.y >= 0.0) {
    t = hit.x;
    col = shadeFigure(eye + rd * t, rd, i32(hit.y));
    // far figures sink into the evening haze too
    col = mix(col, flat(1, 0.0, 2.0), smoothstep(22.0, 60.0, t) * 0.5);
  } else if (tg <= tmax) {
    col = ground(eye + rd * tg, tg, rd);
  } else if (fk >= 0) {
    let p = eye + rd * tf;
    col = flat(fk, p.x, p.y);
  } else {
    let p = eye + rd * tc;
    col = cloth(p.x, p.y);
    t = 90.0;
  }
  return vec4<f32>(col, clamp(t / 100.0, 0.0, 1.0));
}
