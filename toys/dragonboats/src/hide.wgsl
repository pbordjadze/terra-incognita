// The figures: each piece of hide drawn as the light comes through it onto the gauze. A piece is a polygon
// (or, for a carved word, a polyline) given in its own units; the fragment measures how far inside it each
// pixel lies, so the hide's dark cut rim, its dye, its carved openings and how soft its shadow falls (the
// further a piece is held back from the screen, the softer) all come from that one distance. Pieces are
// multiplied into a white layer, as light through two hides is light through both. A set piece's parts are
// one hide dyed in several places (`fs_inlay`): a part lies over the rest of its own hide, not through it.

struct U { size: vec2<f32>, time: f32, ppp: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var<storage, read> verts: array<vec2<f32>>;

struct I {
  @location(0) pos: vec2<f32>,
  @location(1) axis: vec2<f32>,
  @location(2) bbox: vec4<f32>,
  @location(3) poly: vec2<u32>,
  @location(4) dye: vec4<f32>,
  @location(5) pat: vec4<f32>,
};

struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) local: vec2<f32>,
  @location(1) @interpolate(flat) poly: vec2<u32>,
  @location(2) @interpolate(flat) dye: vec4<f32>,
  @location(3) @interpolate(flat) pat: vec4<f32>,
  @location(4) @interpolate(flat) s: f32,
};

@vertex fn vs_main(@builtin(vertex_index) vi: u32, i: I) -> VO {
  let corner = array<vec2<f32>, 6>(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[vi];
  let s = max(length(i.axis), 1e-4);
  // room for the soft edge of a piece held back from the screen
  let pad = (abs(i.pat.z) * 2.5 + 2.0) / s + abs(i.pat.w);
  let lo = i.bbox.xy - vec2(pad);
  let hi = i.bbox.zw + vec2(pad);
  let l = mix(lo, hi, corner);
  // local y is up; the screen's y is down
  let px = i.pos + vec2(i.axis.x * l.x - i.axis.y * l.y, -(i.axis.y * l.x + i.axis.x * l.y));
  var o: VO;
  o.pos = vec4(px / u.size * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
  o.local = l;
  o.poly = i.poly;
  o.dye = i.dye;
  o.pat = i.pat;
  o.s = s;
  return o;
}

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

// signed distance to a closed polygon (negative inside), any simple shape
fn polygon(p: vec2<f32>, off: u32, n: u32) -> f32 {
  var d = dot(p - verts[off], p - verts[off]);
  var s = 1.0;
  var j = n - 1u;
  for (var k = 0u; k < n; k = k + 1u) {
    let a = verts[off + k];
    let b = verts[off + j];
    let e = b - a;
    let w = p - a;
    let q = w - e * clamp(dot(w, e) / max(dot(e, e), 1e-9), 0.0, 1.0);
    d = min(d, dot(q, q));
    let c0 = p.y >= a.y; let c1 = b.y > p.y; let c2 = e.x * w.y > e.y * w.x;
    if ((c0 && c1 && c2) || (!c0 && !c1 && !c2)) { s = -s; }
    j = k;
  }
  return s * sqrt(d);
}

// distance to an open polyline (a carved word's strokes; a break where a vertex is far off, x > 1e5)
fn polyline(p: vec2<f32>, off: u32, n: u32) -> f32 {
  var d = 1e9;
  for (var k = 0u; k + 1u < n; k = k + 1u) {
    let a = verts[off + k];
    let b = verts[off + k + 1u];
    if (a.x > 1e5 || b.x > 1e5) { continue; }
    let e = b - a;
    let w = p - a;
    let q = w - e * clamp(dot(w, e) / max(dot(e, e), 1e-9), 0.0, 1.0);
    d = min(d, length(q));
  }
  return d;
}

// a thin carved line where `v` crosses a whole number, `w` its width in the same measure
fn cutline(v: f32, w: f32) -> f32 {
  let f = abs(fract(v + 0.5) - 0.5);
  return 1.0 - smoothstep(w * 0.5, w, f);
}

// The carving: how much of the hide is cut away (light comes through white) at `p`, in pattern cells of
// size `k`. Each is a motif the carvers used: scales, waves, coins, the comb of a mane, dots punched out.
fn carving(kind: i32, p0: vec2<f32>, k: f32, aa: f32) -> f32 {
  let p = p0 / k;
  let w = max(aa / k, 0.05);
  switch kind {
    case 1: {
      // scales: rows of overlapping arcs, each row shifted half a scale
      let row = floor(p.y);
      let q = vec2(p.x + 0.5 * (row - 2.0 * floor(row * 0.5)), p.y);
      let c = vec2(floor(q.x) + 0.5, floor(q.y));
      let r = length(q - c);
      return (1.0 - smoothstep(w * 0.6, w * 1.3, abs(r - 0.62))) * step(c.y, q.y);
    }
    case 2: {
      // waves: crests of curls, a row of hooks
      let x = fract(p.x) - 0.5;
      let y = p.y - floor(p.y);
      let r = length(vec2(x, y - 0.45));
      let hook = (1.0 - smoothstep(w * 0.5, w * 1.1, abs(r - 0.3))) * step(0.0, x + 0.12 * sin(y * 9.0));
      let lines = cutline(p.y * 2.0 + 0.15 * sin(p.x * 6.2832), w * 2.0) * 0.8;
      return max(hook, lines);
    }
    case 3: {
      // coins: a ring with a square hole, in a grid
      let q = fract(p) - 0.5;
      let r = length(q);
      let ring = 1.0 - smoothstep(w * 0.5, w * 1.2, abs(r - 0.36));
      let sq = max(abs(q.x), abs(q.y));
      let hole = 1.0 - smoothstep(0.1, 0.1 + w, sq);
      return max(ring, hole);
    }
    case 4: {
      // a comb: long cuts fanning along the piece (a mane, a tail, a flag's fringe, willow leaves)
      return cutline(p.x + 0.25 * sin(p.y * 1.7), w * 1.6) * smoothstep(0.0, 0.6, fract(p.y * 0.5) + 0.3);
    }
    case 5: {
      // dots punched in a grid
      let q = fract(p) - 0.5;
      return 1.0 - smoothstep(0.16, 0.16 + w, length(q));
    }
    case 6: {
      // cloth: fine lines across, as a coat's folds are cut
      return cutline(p.y + 0.2 * sin(p.x * 3.0), w * 1.4);
    }
    case 7: {
      // lattice: a window's diagonal grid
      return max(cutline(p.x + p.y, w * 1.5), cutline(p.x - p.y, w * 1.5));
    }
    default: { return 0.0; }
  }
}

// the light through the piece at this pixel (rgb) and how much of the pixel the piece covers (a)
fn hide(v: VO) -> vec4<f32> {
  let kind = i32(v.pat.x);
  let aa = 0.85 / v.s;                       // a pixel, in the piece's units
  let blur = max(abs(v.pat.z) / v.s, aa);    // the shadow's softness, in the piece's units
  var d: f32;
  if (v.pat.w < 0.0) {
    // a carved word: strokes of half-width -pat.w
    d = polyline(v.local, v.poly.x, v.poly.y) + v.pat.w;
  } else {
    d = polygon(v.local, v.poly.x, v.poly.y);
  }
  if (kind == 2) {
    // water: its top edge a row of crests, rolling (the strip is laid whole, so it has no seams)
    let x = v.local.x;
    let crest = 0.055 * sin(x * 2.1 + u.time * 1.3) + 0.03 * sin(x * 5.3 - u.time * 0.7) + 0.02 * abs(sin(x * 1.05));
    d = max(d, v.local.y - crest);
  }
  let cover = 1.0 - smoothstep(-blur, blur, d);
  if (cover <= 0.001) { return vec4(1.0, 1.0, 1.0, 0.0); }
  // the hide itself: a little thicker here and there, its fibres along the piece
  let n = vnoise(v.local * 9.0) * 0.6 + vnoise(v.local * vec2(40.0, 6.0)) * 0.4;
  var trans = v.dye.rgb * (0.82 + 0.3 * n);
  // the cut edge reads dark: the knife leaves the hide's whole thickness there
  let rim = max(v.pat.w, 0.0);
  if (rim > 0.0) {
    let edge = 1.0 - smoothstep(rim * 0.7, rim * 0.7 + aa * 1.5, -d);
    trans = mix(trans, vec3(0.05, 0.035, 0.02), edge);
    // the carving, kept a rim's width inside the edge
    let inside = smoothstep(rim * 1.6, rim * 2.6, -d);
    let cut = carving(abs(kind), v.local, max(abs(v.pat.y), 1e-3), aa) * inside;
    if (kind < 0) {
      // painted, not cut: the dye laid dark in the motif
      trans = mix(trans, trans * 0.25, cut);
    } else {
      trans = mix(trans, vec3(1.0), cut);
    }
  }
  return vec4(trans, cover);
}

// a separate piece: the layer is multiplied by the light through it
@fragment fn fs_main(v: VO) -> @location(0) vec4<f32> {
  let h = hide(v);
  if (h.a <= 0.001) { discard; }
  return vec4(mix(vec3(1.0), h.rgb, h.a), 1.0);
}

// a part of a set piece's one hide, dyed and carved in its own place: it takes the place of what lies
// under it (its carving still cut through to the lamp)
@fragment fn fs_inlay(v: VO) -> @location(0) vec4<f32> {
  let h = hide(v);
  if (h.a <= 0.001) { discard; }
  return h;
}
