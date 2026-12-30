// The blocks carved for one impression. Each cut is one shape (a rounded box, a piece's pentagon, an oval,
// a piece's written face from the faces sheet, an arc, a tapering brush stroke, an oval's ring or a fan's leaf) and says how much of each block's ink it leaves: three
// targets of three blocks each, the fourth channel what it covers. The "over" pipeline cuts a shape out of
// every block beneath (a piece hides the board's lines), the "ink" pipeline only adds to its own blocks.
//
// Targets: 0 = sumi (the key block), usuzumi (pale ink), beni (red); 1 = kaya (the board's yellow), tsuge
// (boxwood), ai (indigo); 2 = brass (the glue the brass dust sticks to), emboss (the blind printing's
// height), shitan (dark wood).

struct U {
  size: vec2<f32>,
  ppp: f32,
  _p: f32,
};
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var faces: texture_2d<f32>;
@group(0) @binding(2) var fs: sampler;

struct In {
  @location(0) center: vec2<f32>,
  @location(1) half: vec2<f32>,
  // angle, shape, param, soft
  @location(2) a: vec4<f32>,
  // knife wobble, unused, bevel, fade
  @location(3) b: vec4<f32>,
  @location(4) ink0: vec4<f32>,
  @location(5) ink1: vec4<f32>,
  @location(6) ink2: vec4<f32>,
};

struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) local: vec2<f32>,
  @location(1) @interpolate(flat) half: vec2<f32>,
  @location(2) @interpolate(flat) a: vec4<f32>,
  @location(3) @interpolate(flat) b: vec4<f32>,
  @location(4) @interpolate(flat) ink0: vec4<f32>,
  @location(5) @interpolate(flat) ink1: vec4<f32>,
  @location(6) @interpolate(flat) ink2: vec4<f32>,
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, c: In) -> VO {
  let corner = array<vec2<f32>, 6>(
    vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
    vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[vi];
  // the quad a little past the shape, for its soft edge
  let pad = c.a.w * 2.0 + 2.0;
  // an arc's quad holds its whole circle and its thickness
  let reach = select(c.half, vec2(c.half.x + c.half.y), (c.a.y > 3.5 && c.a.y < 4.5) || c.a.y > 6.5);
  let local = corner * (reach + vec2(pad));
  let cs = cos(c.a.x);
  let sn = sin(c.a.x);
  let px = c.center + vec2(local.x * cs - local.y * sn, local.x * sn + local.y * cs);
  var o: VO;
  o.pos = vec4(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, 0.0, 1.0);
  o.local = local;
  o.half = c.half;
  o.a = c.a;
  o.b = c.b;
  o.ink0 = c.ink0;
  o.ink1 = c.ink1;
  o.ink2 = c.ink2;
  return o;
}

fn sd_box(p: vec2<f32>, h: vec2<f32>, r: f32) -> f32 {
  let q = abs(p) - h + vec2(r);
  return length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// the distance to the line through a and b, positive on its right (outside, going round clockwise on screen)
fn side(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let e = normalize(b - a);
  return (p - a).x * e.y - (p - a).y * e.x;
}

// a shogi piece: its point toward local -y, its shoulders, its base
fn sd_piece(p: vec2<f32>, h: vec2<f32>) -> f32 {
  let apex = vec2(0.0, -h.y);
  let sr = vec2(h.x * 0.82, -h.y * 0.42);
  let sl = vec2(-h.x * 0.82, -h.y * 0.42);
  let br = vec2(h.x, h.y);
  let bl = vec2(-h.x, h.y);
  var d = side(p, apex, sr);
  d = max(d, side(p, sr, br));
  d = max(d, side(p, br, bl));
  d = max(d, side(p, bl, sl));
  d = max(d, side(p, sl, apex));
  return d;
}

// an arc of a circle (radius r, thickness 2t) round local -y, spanning `ap` radians each side (Inigo
// Quilez's arc)
fn sd_arc(p: vec2<f32>, r: f32, t: f32, ap: f32) -> f32 {
  let q = vec2(abs(p.x), -p.y);
  let sc = vec2(sin(ap), cos(ap));
  let d = select(abs(length(q) - r), length(q - sc * r), sc.y * q.x > sc.x * q.y);
  return d - t;
}

// a brush stroke along local x, from -h.x (radius h.y) to h.x (radius h.y * k): a capsule that tapers
// (Inigo Quilez's uneven capsule)
fn sd_taper(p: vec2<f32>, h: vec2<f32>, k: f32) -> f32 {
  let len = max(2.0 * h.x, 0.001);
  let r1 = h.y;
  let r2 = h.y * k;
  let q = vec2(abs(p.y), p.x + h.x);
  let b = clamp((r1 - r2) / len, -0.99, 0.99);
  let a = sqrt(1.0 - b * b);
  let kk = dot(q, vec2(-b, a));
  if (kk < 0.0) {
    return length(q) - r1;
  }
  if (kk > a * len) {
    return length(q - vec2(0.0, len)) - r2;
  }
  return dot(q, vec2(a, b)) - r1;
}

// a smooth value noise (the knife's wander), without trigonometry
fn hash2(p: vec2<f32>) -> f32 {
  var q = fract(vec3(p.x, p.y, p.x) * 0.1031);
  q = q + dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
fn wob(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}

struct FO {
  @location(0) t0: vec4<f32>,
  @location(1) t1: vec4<f32>,
  @location(2) t2: vec4<f32>,
};

@fragment fn fs_main(i: VO) -> FO {
  let p = i.local;
  let h = i.half;
  let shape = i.a.y;
  let soft = max(i.a.w, 0.35);
  // the face sheet sampled for every shape (outside any branch: a browser's shader compiler wants its
  // derivatives in uniform control flow), its cell picked by `param`
  let cell = i.a.z;
  let col = cell - 8.0 * floor(cell / 8.0);
  let row = floor(cell / 8.0);
  let uv_cell = clamp(p / h * 0.5 + vec2(0.5), vec2(0.0), vec2(1.0));
  let uv = (vec2(col, row) + uv_cell) / vec2(8.0, 2.0);
  let glyph = textureSample(faces, fs, uv).r;
  var d: f32;
  if (shape < 0.5) {
    d = sd_box(p, h, i.a.z);
  } else if (shape < 1.5) {
    d = sd_piece(p, h);
  } else if (shape < 2.5) {
    let k = length(p / h);
    d = (k - 1.0) * min(h.x, h.y);
  } else if (shape < 3.5) {
    // the written face: ink where the sheet has it, inside the cell
    d = select(1.0, (0.5 - glyph) * 3.0, all(abs(p) <= h));
  } else if (shape < 4.5) {
    d = sd_arc(p, h.x, h.y, i.a.z);
  } else if (shape < 5.5) {
    d = sd_taper(p, h, i.a.z);
  } else if (shape < 6.5) {
    // a ring round an oval, `param` its half thickness (pixels): a growth ring of the grain
    let k = length(p / h);
    d = abs((k - 1.0) * min(h.x, h.y)) - i.a.z;
  } else {
    // a fan's leaf: the band of radius h.x, half width h.y, round local -y, cut straight along its
    // sticks `param` radians each side
    let q = vec2(abs(p.x), -p.y);
    let rq = length(q);
    let off = atan2(q.x, q.y) - i.a.z;
    d = max(abs(rq - h.x) - h.y, off * rq);
  }
  // a carved line's edge: the knife never runs quite true, so the key block's edges wobble a hair
  // (a written face and every cut that asks: `b.x`, the wobble in pixels)
  let knife = select(i.b.x, max(i.b.x, 0.45 * u.ppp), shape > 2.5 && shape < 3.5);
  d = d + knife * (wob(p / max(u.ppp, 1.0) * 1.3) - 0.5);
  var cov = clamp(0.5 - d / soft, 0.0, 1.0);
  // the printer's wipe (bokashi): the block's ink full from local -y, fading out toward +y
  if (i.b.w > 0.0) {
    // the cloth's wipe is never quite straight across the block
    let wob = 0.018 * sin(p.x * 0.009 + i.b.w * 40.0) + 0.009 * sin(p.x * 0.031 + 1.3);
    let k = clamp((p.y + h.y) / max(2.0 * h.y, 0.001) + wob, 0.0, 1.0);
    let w = 1.0 - smoothstep(i.b.w, 1.0, k);
    cov = cov * w;
  }
  // blind printing: a bevel's height rising from the edge
  let bevel = select(1.0, clamp(-d / max(i.b.z, 0.5), 0.0, 1.0), i.b.z > 0.0);
  var o: FO;
  o.t0 = vec4(i.ink0.xyz * cov, cov);
  o.t1 = vec4(i.ink1.xyz * cov, cov);
  o.t2 = vec4(vec3(i.ink2.x, i.ink2.y * bevel, i.ink2.z) * cov, cov);
  return o;
}
