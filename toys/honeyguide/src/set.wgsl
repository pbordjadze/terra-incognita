// The set: each piece of scrap on the animation table, lit by the stand's lamp. A piece is an outline (a
// distance field in pixels, `shape`) cut from some stuff (`stuff`): painted tin with its cut edge bare and
// rust coming through; printed can with its bands and lettering; inner tube; wire; hessian with its weave
// and fraying; a printed rag; cotton wool; cellophane over the fire's lamp; sponge; resin honey; cork and
// wood; a bottle cap's crimped metal; and a shadow, which falls first on whatever is behind.
// Every piece has thickness: its rim turns down to the table, so the lamp catches one side of it and leaves
// the other in shade.

struct L { size: vec2<f32>, dir: vec2<f32>, key: vec4<f32>, fill: vec4<f32>, p: vec4<f32> };
@group(0) @binding(0) var<uniform> l: L;

struct VI {
  @location(0) ch: vec4<f32>,
  @location(1) misc: vec4<f32>,
  @location(2) col: vec4<f32>,
  @location(3) col2: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) q: vec2<f32>,
  @location(1) @interpolate(flat) h: vec2<f32>,
  @location(2) @interpolate(flat) misc: vec4<f32>,
  @location(3) @interpolate(flat) col: vec4<f32>,
  @location(4) @interpolate(flat) col2: vec4<f32>,
  @location(5) @interpolate(flat) rot: vec2<f32>,
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, v: VI) -> VO {
  var corners = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
                                    vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
  let k = corners[vi];
  let mat = u32(v.misc.z + 0.5);
  var m = 2.0 * max(l.p.y, 1.0) + 2.0 * floor(v.misc.w / 4096.0) * 0.25;
  if (mat == 12u) { m = m + v.col2.w; }
  if (mat == 7u) { m = m + 0.35 * min(v.ch.z, v.ch.w); }
  let q = k * (v.ch.zw + vec2<f32>(m, m));
  let c = cos(v.misc.x);
  let s = sin(v.misc.x);
  let p = v.ch.xy + vec2<f32>(c * q.x - s * q.y, s * q.x + c * q.y);
  var o: VO;
  o.pos = vec4<f32>(p.x / l.size.x * 2.0 - 1.0, 1.0 - p.y / l.size.y * 2.0, 0.0, 1.0);
  o.q = q;
  o.h = v.ch.zw;
  o.misc = v.misc;
  o.col = v.col;
  o.col2 = v.col2;
  o.rot = vec2<f32>(c, s);
  return o;
}

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p: vec2<f32>) -> f32 {
  return 0.55 * vnoise(p) + 0.3 * vnoise(p * 2.1 + 7.3) + 0.15 * vnoise(p * 4.3 + 1.9);
}

fn sd_tri(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
  let e0 = p1 - p0; let e1 = p2 - p1; let e2 = p0 - p2;
  let v0 = p - p0; let v1 = p - p1; let v2 = p - p2;
  let pq0 = v0 - e0 * clamp(dot(v0, e0) / dot(e0, e0), 0.0, 1.0);
  let pq1 = v1 - e1 * clamp(dot(v1, e1) / dot(e1, e1), 0.0, 1.0);
  let pq2 = v2 - e2 * clamp(dot(v2, e2) / dot(e2, e2), 0.0, 1.0);
  let s = sign(e0.x * e2.y - e0.y * e2.x);
  let d = min(min(vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x)),
                  vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x))),
                  vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x)));
  return -sqrt(d.x) * sign(d.y);
}

// The outline, in pixels: below zero inside.
fn shape(q: vec2<f32>, h: vec2<f32>, kind: u32, seed: f32, r: f32) -> f32 {
  let m = min(h.x, h.y);
  if (kind == 0u || kind == 7u) {
    let k0 = length(q / h);
    let k1 = max(length(q / (h * h)), 1e-4);
    var d = k0 * (k0 - 1.0) / k1;
    if (kind == 7u) {
      let a = atan2(q.y, q.x);
      d = d + m * 0.22 * (vnoise(vec2<f32>(a * 2.2 + seed, seed * 0.37)) - 0.5) * 2.0;
    }
    return d;
  }
  if (kind == 1u) {
    let rr = min(r, m);
    let b = abs(q) - h + vec2<f32>(rr, rr);
    return length(max(b, vec2<f32>(0.0))) + min(max(b.x, b.y), 0.0) - rr;
  }
  if (kind == 2u) {
    let a = max(h.x - h.y, 0.0);
    return length(vec2<f32>(q.x - clamp(q.x, -a, a), q.y)) - h.y;
  }
  if (kind == 3u) {
    let rad = (h.x * h.x + h.y * h.y) / (2.0 * h.y);
    let off = rad - h.y;
    return max(length(q - vec2<f32>(0.0, -off)) - rad, length(q - vec2<f32>(0.0, off)) - rad);
  }
  if (kind == 4u) {
    let a = atan2(q.y, q.x);
    let rim = h.x * (1.0 - 0.06 * (0.5 + 0.5 * cos(a * 21.0)));
    return length(q) - rim;
  }
  if (kind == 5u) {
    var d = -1e5;
    for (var i = 0; i < 4; i = i + 1) {
      let fi = f32(i);
      let tilt = (hash(vec2<f32>(seed, fi)) - 0.5) * 0.5;
      let a = fi * 1.5707963 + tilt;
      let n = vec2<f32>(cos(a), sin(a));
      let ext = select(h.y, h.x, i % 2 == 0) * (0.82 + 0.18 * hash(vec2<f32>(fi, seed + 3.0)));
      d = max(d, dot(q, n) - ext);
    }
    return d;
  }
  // a triangle pointing along +x
  return sd_tri(q, vec2<f32>(h.x, 0.0), vec2<f32>(-h.x, h.y), vec2<f32>(-h.x, -h.y));
}

struct Out { rgb: vec3<f32>, a: f32, spec: f32, glow: f32, tilt: vec2<f32> };

fn hessian(q: vec2<f32>, ppp: f32) -> f32 {
  let per = 3.0 * ppp;
  let g = q / per;
  let c = floor(g);
  let fx = fract(g.x) - 0.5;
  let fy = fract(g.y) - 0.5;
  let over = abs((c.x + c.y) % 2.0);
  let tw = 0.75 + 0.5 * vnoise(vec2<f32>(c.x * 0.9, g.y * 0.07));
  let tf = 0.75 + 0.5 * vnoise(vec2<f32>(g.x * 0.07, c.y * 0.9 + 31.0));
  let warp = sqrt(max(1.0 - 4.0 * fx * fx / (tw * tw), 0.0));
  let weft = sqrt(max(1.0 - 4.0 * fy * fy / (tf * tf), 0.0));
  let v = max(mix(weft, warp, over), mix(warp, weft, over) * 0.55);
  return (0.62 + 0.38 * v) * (0.9 + 0.2 * vnoise(c * vec2<f32>(0.23, 0.31)));
}

fn print(q: vec2<f32>, h: vec2<f32>, seed: f32, ppp: f32) -> f32 {
  // a capulana's motif: rings with a dot, in rows, half a step apart
  let per = 13.0 * ppp;
  let row = floor(q.y / per);
  let g = vec2<f32>(q.x / per + 0.5 * (row % 2.0) + seed * 0.13, q.y / per);
  let f = fract(g) - 0.5;
  let r = length(f);
  let ring = smoothstep(0.06, 0.03, abs(r - 0.32));
  let pip = smoothstep(0.12, 0.09, r);
  let hem = smoothstep(2.5 * ppp, 1.0 * ppp, h.y - abs(q.y)) * 0.0 + step(h.y - 3.0 * ppp, abs(q.y));
  return clamp(ring + pip + hem, 0.0, 1.0);
}

fn stuff(mat: u32, q: vec2<f32>, h: vec2<f32>, d: f32, seed: f32, col: vec4<f32>, col2: vec4<f32>, ppp: f32) -> Out {
  var o: Out;
  o.rgb = col.rgb; o.a = col.a; o.spec = 0.05; o.glow = 0.0; o.tilt = vec2<f32>(0.0);
  let inside = -d;
  let sp = q + vec2<f32>(seed * 17.0, seed * 5.0);
  if (mat == 0u) {
    let brush = vnoise(vec2<f32>(sp.x * 0.04 / ppp, sp.y * 0.6 / ppp));
    o.rgb = col.rgb * (0.9 + 0.14 * brush);
  } else if (mat == 1u || mat == 2u) {
    // dents in the sheet
    let e = 9.0 * ppp;
    let dent = 34.0 * ppp;
    let n0 = fbm(sp / dent);
    o.tilt = vec2<f32>(fbm((sp + vec2<f32>(e, 0.0)) / dent) - n0, fbm((sp + vec2<f32>(0.0, e)) / dent) - n0) * 1.1;
    var base = col.rgb;
    if (mat == 2u) {
      let b = fract(q.y / max(h.y * 0.9, 2.0) + seed * 0.071);
      let lettering = step(0.62, hash(floor(vec2<f32>(q.x / (3.0 * ppp), q.y / (4.0 * ppp)))));
      if (b < 0.4) { base = col2.rgb; if (b > 0.12 && b < 0.3) { base = mix(base, vec3<f32>(0.93, 0.9, 0.82), lettering); } }
      else if (b < 0.5) { base = vec3<f32>(0.9, 0.88, 0.8); }
      o.spec = 0.55;
    } else {
      o.spec = 0.3;
      // rust where the paint has gone
      let rust = smoothstep(0.72, 0.84, fbm(sp / (11.0 * ppp))) * smoothstep(6.0 * ppp, 0.0, inside) + 0.5 * smoothstep(0.8, 0.9, fbm(sp / (7.0 * ppp)));
      base = mix(base, col2.rgb * (0.7 + 0.5 * hash(floor(sp / ppp))), rust * col2.a);
      // scratches through the paint
      let sc = smoothstep(0.985, 1.0, vnoise(vec2<f32>(sp.x * 0.5 / ppp, sp.y * 0.02 / ppp)));
      base = mix(base, vec3<f32>(0.72, 0.72, 0.7), sc * 0.6);
    }
    // the shears' cut: bare metal along the edge
    let edge = smoothstep(1.6 * ppp, 0.5 * ppp, inside);
    o.rgb = mix(base, vec3<f32>(0.8, 0.8, 0.78), edge * 0.85);
  } else if (mat == 3u) {
    let scuff = vnoise(vec2<f32>(sp.x * 0.03 / ppp, sp.y * 0.4 / ppp));
    let talc = step(0.93, hash(floor(sp / (1.5 * ppp))));
    o.rgb = col.rgb * (0.85 + 0.3 * scuff) + vec3<f32>(0.08) * talc;
    o.spec = 0.16;
  } else if (mat == 4u) {
    o.spec = 0.7;
  } else if (mat == 5u) {
    let wv = hessian(q + vec2<f32>(seed * 3.0, 0.0), ppp);
    o.rgb = col.rgb * wv;
    // the cut edge frays: threads loose, gaps between
    let fray = smoothstep(3.0 * ppp, 0.0, inside);
    let keep = step(0.45, hash(floor((q + seed) / (1.7 * ppp))));
    o.a = col.a * mix(1.0, keep, fray) * (0.82 + 0.18 * wv);
    o.spec = 0.02;
  } else if (mat == 6u) {
    let pr = print(q, h, seed, ppp);
    o.rgb = mix(col.rgb, col2.rgb, pr) * (0.9 + 0.12 * hessian(q, ppp * 0.6));
    o.tilt = vec2<f32>(0.25 * sin(q.x / (9.0 * ppp) + seed), 0.0);
    o.spec = 0.03;
  } else if (mat == 7u) {
    let fib = fbm(sp / (5.0 * ppp));
    let streak = vnoise(vec2<f32>(sp.x / (1.2 * ppp), sp.y / (9.0 * ppp)));
    let fuzz = 0.35 * min(h.x, h.y);
    o.a = col.a * smoothstep(fuzz, -fuzz * 0.4, d) * (0.45 + 0.55 * fib) * (0.85 + 0.15 * streak);
    o.rgb = col.rgb * (0.78 + 0.3 * fib);
    o.spec = 0.0;
    o.glow = 0.25;
  } else if (mat == 8u) {
    let core = smoothstep(0.0, 0.7 * min(h.x, h.y), inside);
    let crinkle = abs(vnoise(sp / (4.0 * ppp)) - 0.5) * 2.0;
    o.rgb = mix(col.rgb, col2.rgb, core) + vec3<f32>(0.35) * smoothstep(0.85, 1.0, 1.0 - crinkle);
    o.a = col.a * (0.6 + 0.3 * crinkle);
    o.glow = 1.0;
    o.spec = 0.0;
  } else if (mat == 9u) {
    // the comb: sponge cut and its cells pressed in, filled with honey
    let s = 5.0 * ppp;
    let g = vec2<f32>(q.x / (s * 1.732), q.y / s);
    let row = floor(g.y);
    let gx = g.x + 0.5 * (row % 2.0);
    let f = vec2<f32>(fract(gx) - 0.5, fract(g.y) - 0.5);
    let wall = smoothstep(0.32, 0.42, max(abs(f.x) * 1.1, abs(f.y)));
    let pore = step(0.8, hash(floor(sp / (1.2 * ppp))));
    o.rgb = mix(col2.rgb, col.rgb, wall) * (1.0 - 0.25 * pore);
    o.spec = 0.35 * (1.0 - wall);
    o.glow = 0.15;
  } else if (mat == 10u) {
    o.rgb = col.rgb * (0.8 + 0.4 * smoothstep(0.0, min(h.x, h.y), inside));
    o.spec = 1.0;
    o.glow = 0.35;
  } else if (mat == 11u) {
    let grain = fract(q.y / (2.2 * ppp) + 1.5 * vnoise(sp / (14.0 * ppp)));
    o.rgb = col.rgb * (0.82 + 0.22 * smoothstep(0.1, 0.5, grain));
    o.spec = 0.06;
  } else if (mat == 13u) {
    let r = length(q) / max(h.x, 1.0);
    let a = atan2(q.y, q.x);
    let crimp = smoothstep(0.78, 0.9, r);
    o.tilt = vec2<f32>(cos(a), sin(a)) * crimp * (0.6 + 0.6 * cos(a * 21.0));
    let face = smoothstep(0.58, 0.54, r);
    o.rgb = mix(col.rgb, col2.rgb, face * col2.a);
    o.spec = 0.8;
  }
  return o;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let ppp = max(l.p.y, 1.0);
  let kind = u32(i.misc.y + 0.5);
  let mat = u32(i.misc.z + 0.5);
  let seed = i.misc.w - 4096.0 * floor(i.misc.w / 4096.0);
  let blur = floor(i.misc.w / 4096.0) * 0.25;
  let r = i.col2.w;
  let d = shape(i.q, i.h, kind, seed, r);
  if (mat == 12u) {
    let soft = max(r, 1.0) + blur;
    let a = i.col.a * smoothstep(soft, -soft, d);
    return vec4<f32>(0.0, 0.0, 0.0, a);
  }
  var o = stuff(mat, i.q, i.h, d, seed, i.col, i.col2, ppp);
  let edge = 0.55 * ppp + blur;
  var cover = smoothstep(edge, -edge, d);
  // out of focus, a piece's own detail goes soft with its edge
  let defocus = clamp(blur / (5.0 * ppp), 0.0, 0.85);
  if (mat != 8u && mat != 7u) { o.rgb = mix(o.rgb, i.col.rgb * 0.95, defocus); }
  if (mat == 7u) { cover = 1.0; }
  let a = o.a * cover;
  if (a < 0.002) { discard; }
  // the rim turning down to the table: a bevel as wide as the stuff is thick
  var bw = 1.4 * ppp;
  if (mat == 3u) { bw = 0.8 * min(i.h.x, i.h.y); }
  if (mat == 4u) { bw = i.h.y; }
  if (mat == 7u || mat == 10u || mat == 11u) { bw = 0.6 * min(i.h.x, i.h.y); }
  if (mat == 5u || mat == 6u) { bw = 2.4 * ppp; }
  let e = 0.75 * ppp;
  let gx = shape(i.q + vec2<f32>(e, 0.0), i.h, kind, seed, r) - d;
  let gy = shape(i.q + vec2<f32>(0.0, e), i.h, kind, seed, r) - d;
  var g = vec2<f32>(gx, gy);
  let gl = length(g);
  if (gl > 1e-5) { g = g / gl; }
  let slope = 1.8 * (1.0 - clamp(-d / bw, 0.0, 1.0)) * (1.0 - defocus);
  let tl = (g * slope + o.tilt) * (1.0 - defocus);
  // into the screen's frame (the piece is turned)
  let ts = vec2<f32>(i.rot.x * tl.x - i.rot.y * tl.y, i.rot.y * tl.x + i.rot.x * tl.y);
  let n = normalize(vec3<f32>(ts, 1.0));
  let lamp = normalize(vec3<f32>(l.dir, 1.1));
  var diff = max(dot(n, lamp), 0.0);
  if (mat == 7u) { diff = 0.55 + 0.45 * diff; }
  let hv = normalize(lamp + vec3<f32>(0.0, 0.0, 1.0));
  let spec = pow(max(dot(n, hv), 0.0), 36.0) * o.spec;
  var rgb = o.rgb * (l.fill.rgb + l.key.rgb * diff) + l.key.rgb * spec;
  rgb = mix(rgb, o.rgb * (0.6 + 0.6 * l.key.rgb), o.glow);
  return vec4<f32>(rgb * a, a);
}
