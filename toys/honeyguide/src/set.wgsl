// The set: every piece of plasticine on it, lit by the studio's lamps. A piece is an outline (a distance
// field in pixels, `shape`) modelled in clay and worked (`stuff`): pressed by hand, its fingerprints and
// the thumb's smears left in it; smoothed; two colours kneaded and not quite mixed; rolled into a sausage
// or a strand; scored with a comb; a ground with dots of another clay pressed in; lumps pinched off for
// smoke; flames kneaded from orange and yellow; a comb's cells pressed with a hexagonal pencil; honey
// glossed wet; long loop-tool grooves; a disc pressed flat; and a shadow, which falls first on whatever is
// behind. Clay is thick: every piece swells up from its edge like a pressed lump, so the lamp catches one
// side and leaves the other in shade, and its surface is matt with a waxy sheen.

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
      // lumpy all round: noise on the direction, so the outline closes on itself without a seam
      let dir = q / max(length(q), 1e-3);
      d = d + m * 0.22 * (vnoise(dir * 1.6 + vec2<f32>(seed, seed * 0.37)) - 0.5) * 2.0;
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

struct Out { rgb: vec3<f32>, a: f32, spec: f32, glow: f32, tilt: vec2<f32>, round: f32 };

// A fingerprint pressed into the clay: a patch of fine concentric ridges, an oval whorl, where a finger
// pushed. Returns the ridges' slope (a tilt for the normal) and how strongly the patch shows.
fn prints(q: vec2<f32>, seed: f32, ppp: f32, amount: f32) -> vec2<f32> {
  let cell = 26.0 * ppp;
  let g = (q + vec2<f32>(seed * 13.0, seed * 7.0)) / cell;
  let c = floor(g);
  var tilt = vec2<f32>(0.0);
  for (var dy = -1; dy <= 1; dy = dy + 1) {
    for (var dx = -1; dx <= 1; dx = dx + 1) {
      let cc = c + vec2<f32>(f32(dx), f32(dy));
      let h = hash(cc + seed * 0.13);
      if (h > 0.55) { continue; }
      let o = vec2<f32>(hash(cc * 1.7 + 3.1), hash(cc * 2.3 + 9.7));
      let centre = (cc + o) * cell;
      let a = hash(cc + 5.5) * 3.14159;
      let d = q + vec2<f32>(seed * 13.0, seed * 7.0) - centre;
      let r2 = vec2<f32>(cos(a) * d.x + sin(a) * d.y, -sin(a) * d.x + cos(a) * d.y) / vec2<f32>(1.0, 0.72);
      let r = length(r2);
      let size = (0.45 + 0.35 * h) * cell;
      let fade = smoothstep(size, size * 0.55, r);
      // ridges about half a millimetre apart, as a fingertip's are
      let per = 1.15 * ppp;
      let w = sin(r / per * 6.2832 + 2.0 * vnoise(r2 / (3.0 * ppp)));
      tilt = tilt + normalize(r2 + vec2<f32>(1e-4)) * w * fade * 0.07;
    }
  }
  return tilt * amount;
}

// The thumb's smears: long soft dents where clay was pushed one way, and the tool's fine scrapes.
fn smears(q: vec2<f32>, seed: f32, ppp: f32) -> vec2<f32> {
  let p = q + vec2<f32>(seed * 19.0, seed * 3.0);
  let e = 4.0 * ppp;
  let s = 22.0 * ppp;
  let n0 = fbm(p / s);
  let nx = fbm((p + vec2<f32>(e, 0.0)) / s);
  let ny = fbm((p + vec2<f32>(0.0, e)) / s);
  return vec2<f32>(nx - n0, ny - n0) * 1.4;
}

fn stuff(mat: u32, q: vec2<f32>, h: vec2<f32>, d: f32, seed: f32, col: vec4<f32>, col2: vec4<f32>, ppp: f32) -> Out {
  var o: Out;
  o.rgb = col.rgb; o.a = col.a; o.spec = 0.1; o.glow = 0.0; o.tilt = vec2<f32>(0.0); o.round = 0.5;
  let inside = -d;
  let sp = q + vec2<f32>(seed * 17.0, seed * 5.0);
  let m = min(h.x, h.y);
  // every clay is a little uneven in colour: kneaded, handled, a fleck of another colour picked up
  let mottle = fbm(sp / (9.0 * ppp));
  var base = col.rgb * (0.94 + 0.1 * mottle);
  let fleck = step(0.985, hash(floor(sp / (1.6 * ppp))));
  base = mix(base, base * 0.7, fleck * 0.5);
  var prints_amt = 1.0;
  var smear_amt = 1.0;
  if (mat == 1u) {
    prints_amt = 0.3; smear_amt = 0.45; o.spec = 0.2;
  } else if (mat == 2u) {
    // two colours kneaded together: streaks drawn out the way it was rolled
    let st = vnoise(vec2<f32>(sp.x / (26.0 * ppp) + 2.0 * fbm(sp / (30.0 * ppp)), sp.y / (5.0 * ppp)));
    base = mix(base, col2.rgb, smoothstep(0.55, 0.7, st) * col2.a);
  } else if (mat == 3u || mat == 4u) {
    // rolled: the palms leave it round across, with a pinch or two and its length's faint twist
    o.round = 1.0;
    let pinch = vnoise(vec2<f32>(sp.x / (14.0 * ppp), seed));
    o.tilt = vec2<f32>((pinch - 0.5) * 0.6, 0.0);
    prints_amt = select(0.6, 0.25, mat == 4u);
    smear_amt = 0.4;
  } else if (mat == 5u) {
    // scored with a comb: parallel grooves along the piece, wavering where the hand did
    let wav = 3.0 * ppp * vnoise(vec2<f32>(sp.x / (40.0 * ppp), seed));
    let g = (q.y + wav) / (2.6 * ppp);
    let groove = sin(g * 6.2832);
    o.tilt = vec2<f32>(0.0, groove * 0.35);
    base = base * (0.9 + 0.1 * groove);
    prints_amt = 0.35;
  } else if (mat == 6u) {
    // a printed cloth in clay: rings and dots of the second colour pressed into the ground, in rows
    let per = 13.0 * ppp;
    let row = floor(q.y / per);
    let g = vec2<f32>(q.x / per + 0.5 * (row % 2.0) + seed * 0.13, q.y / per);
    let f = fract(g) - 0.5;
    let wob = 0.04 * (hash(floor(g)) - 0.5);
    let r = length(f);
    let ring = smoothstep(0.07, 0.035, abs(r - 0.3 - wob));
    let pip = smoothstep(0.12, 0.08, r);
    let k = clamp(ring + pip, 0.0, 1.0);
    base = mix(base, col2.rgb * (0.95 + 0.1 * mottle), k);
    // pressed in: each inlay's edge a little sunk
    o.tilt = normalize(f + vec2<f32>(1e-4)) * (ring - pip) * 0.15;
  } else if (mat == 7u) {
    // a lump pinched off: its rim torn, its face pressed by a thumb
    o.round = 0.8;
    prints_amt = 0.35;
  } else if (mat == 8u) {
    // a flame: orange and yellow kneaded, yellow at its heart
    let core = smoothstep(0.0, 0.7 * m, inside);
    base = mix(col.rgb, col2.rgb, core);
    let st = vnoise(vec2<f32>(sp.x / (18.0 * ppp), sp.y / (4.0 * ppp)));
    base = mix(base, col2.rgb, smoothstep(0.6, 0.75, st) * 0.6);
    o.glow = 0.45;
    o.round = 0.7;
    prints_amt = 0.5;
  } else if (mat == 9u) {
    // the comb: a slab whose cells were pressed in one by one with a hexagonal pencil's end
    let s = 5.0 * ppp;
    let g = vec2<f32>(q.x / (s * 1.732), q.y / s);
    let row = floor(g.y);
    let gx = g.x + 0.5 * (row % 2.0);
    let f = vec2<f32>(fract(gx) - 0.5, fract(g.y) - 0.5);
    let hx = max(abs(f.x) * 1.1, abs(f.y));
    let wall = smoothstep(0.3, 0.42, hx);
    base = mix(col2.rgb, col.rgb, wall) * (0.92 + 0.12 * mottle);
    o.tilt = normalize(f + vec2<f32>(1e-4)) * smoothstep(0.22, 0.42, hx) * 0.5;
    o.spec = 0.35 * (1.0 - wall);
    prints_amt = 0.4;
  } else if (mat == 10u) {
    // honey: clay glossed with glycerine, shining wet
    base = col.rgb * (0.8 + 0.4 * smoothstep(0.0, m, inside));
    o.spec = 1.4;
    o.round = 1.0;
    prints_amt = 0.0;
    smear_amt = 0.2;
  } else if (mat == 11u) {
    // long shallow grooves drawn with a loop tool along the piece
    let g = (q.y + 2.0 * ppp * vnoise(vec2<f32>(sp.x / (30.0 * ppp), 3.0))) / (4.2 * ppp);
    let groove = smoothstep(0.75, 1.0, abs(sin(g * 3.1416)));
    o.tilt = vec2<f32>(0.0, cos(g * 3.1416) * groove * 0.3);
    base = base * (0.95 - 0.08 * groove);
    prints_amt = 0.6;
  } else if (mat == 13u) {
    // a disc pressed flat by the thumb, its strokes radiating from the middle
    let a = atan2(q.y, q.x);
    let stroke = vnoise(vec2<f32>(a * 9.0 + seed, length(q) / (30.0 * ppp)));
    o.tilt = vec2<f32>(-sin(a), cos(a)) * (stroke - 0.5) * 0.5;
    base = mix(base, col2.rgb, smoothstep(0.45, 0.95, length(q) / max(h.x, 1.0)) * col2.a);
    prints_amt = 0.5;
  }
  o.tilt = o.tilt + prints(q, seed, ppp, prints_amt) + smears(q, seed, ppp) * 0.25 * smear_amt;
  o.rgb = base;
  return o;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let ppp = max(l.p.y, 1.0);
  let kind = u32(i.misc.y + 0.5);
  let mat = u32(i.misc.z + 0.5);
  // the piece's own number, folded small (a large one would lose the noise's precision)
  let seed = fract((i.misc.w - 4096.0 * floor(i.misc.w / 4096.0)) * 0.01234) * 61.0;
  let blur = floor(i.misc.w / 4096.0) * 0.25;
  let r = i.col2.w;
  let d0 = shape(i.q, i.h, kind, seed, r);
  // no edge of hand-pressed clay is true: it wavers a little along its length
  let wob = min(min(i.h.x, i.h.y) * 0.08, 2.5 * ppp) * (vnoise(i.q / (7.0 * ppp) + seed) - 0.5) * 2.0;
  let d = d0 + select(wob, 0.0, mat == 12u);
  if (mat == 12u) {
    let soft = max(r, 1.0) + blur;
    let a = i.col.a * smoothstep(soft, -soft, d);
    return vec4<f32>(0.0, 0.0, 0.0, a);
  }
  var o = stuff(mat, i.q, i.h, d, seed, i.col, i.col2, ppp);
  let edge = 0.6 * ppp + blur;
  let cover = smoothstep(edge, -edge, d);
  // out of focus, a piece's own marks go soft with its edge
  let defocus = clamp(blur / (5.0 * ppp), 0.0, 0.85);
  o.rgb = mix(o.rgb, i.col.rgb * 0.97, defocus * 0.8);
  let a = o.a * cover;
  if (a < 0.002) { discard; }
  // the clay swells up from its edge: a lump's rounded rise, as wide as the piece is thick
  let m = min(i.h.x, i.h.y);
  // (a big lump is flat on top: its rise is no wider than a thumb can push)
  let bw = clamp(mix(0.35, 1.0, o.round) * m, 1.5 * ppp, 40.0 * ppp);
  let e = 0.75 * ppp;
  let gx = shape(i.q + vec2<f32>(e, 0.0), i.h, kind, seed, r) - d0;
  let gy = shape(i.q + vec2<f32>(0.0, e), i.h, kind, seed, r) - d0;
  var g = vec2<f32>(gx, gy);
  let gl = length(g);
  if (gl > 1e-5) { g = g / gl; }
  let u = clamp(-d / bw, 0.0, 1.0);
  // a quarter round: steep at the edge, flat on top
  let slope = 1.6 * sqrt(max(1.0 - u * u, 0.0)) / max(u + 0.25, 0.25) * 0.35;
  // a far, soft piece shows its form but not the marks in it
  let sharp = 1.0 - defocus;
  let tl = (g * slope + o.tilt * sharp * sharp) * sharp;
  // into the screen's frame (the piece is turned)
  let ts = vec2<f32>(i.rot.x * tl.x - i.rot.y * tl.y, i.rot.y * tl.x + i.rot.x * tl.y);
  let n = normalize(vec3<f32>(ts, 1.0));
  let lamp = normalize(vec3<f32>(l.dir, 1.1));
  let diff = max(dot(n, lamp), 0.0);
  // the fill lamp's softer light from the other side, and the shade where the clay turns under
  let wrap = 0.5 + 0.5 * dot(n, normalize(vec3<f32>(-l.dir * 0.6, 1.0)));
  let under = mix(0.72, 1.0, smoothstep(0.0, 0.35, u));
  let hv = normalize(lamp + vec3<f32>(0.0, 0.0, 1.0));
  // plasticine's waxy sheen: broad and faint, sharper where it was glossed
  let sheen = pow(max(dot(n, hv), 0.0), 10.0) * 0.07 + pow(max(dot(n, hv), 0.0), 60.0) * o.spec * 0.6;
  var rgb = o.rgb * (l.fill.rgb * wrap + l.key.rgb * diff) * under + l.key.rgb * sheen;
  rgb = mix(rgb, o.rgb * (0.75 + 0.45 * l.key.rgb), o.glow);
  return vec4<f32>(rgb * a, a);
}
