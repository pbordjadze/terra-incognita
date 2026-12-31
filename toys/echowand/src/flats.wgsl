// The set's flats, built once (and again when the screen changes shape): what a puppet studio would
// build and paint before the shooting starts and never touch again. Behind everything a painted
// backdrop, the sky and a far mountain in soft distemper; in front of it the Echowand itself, a relief
// flat of carved and plastered board, its limestone striped by water, its ledges set with little
// fir trees of bristle; at its foot cotton wool laid along the waterline for the morning mist.
// The lens is focused on the boatman, so all of this is a little soft (it is drawn at half size).
// Everything here is greys: the film is black and white.
//
// u.size: the target in px; u.k.x: the waterline's height on screen (s units, up); u.k.y: the seed of
// this set's paint (the same every time: a set is built once).

struct U { size: vec2<f32>, k: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;

fn sq(x: f32) -> f32 { return x * x; }

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5;
  var q = p;
  var s = 0.0;
  for (var i = 0; i < 4; i = i + 1) {
    s = s + a * noise2(q);
    q = q * 2.03 + vec2<f32>(17.1, 3.7);
    a = a * 0.5;
  }
  return s;
}

// The wall's top edge: high at the right, falling to the left where the backdrop shows, with the
// fringe of bristle trees along it.
fn crest(x: f32) -> f32 {
  let ridge = 0.84 + 0.14 * smoothstep(-0.9, 0.5, x) + 0.05 * (fbm(vec2<f32>(x * 3.0, 0.5)) - 0.5);
  let trees = 0.028 * pow(noise2(vec2<f32>(x * 70.0, 2.0)), 3.0) + 0.012 * noise2(vec2<f32>(x * 160.0, 7.0));
  return ridge + trees;
}

// The carver's chisel: the plaster cut in small flat facets, each its own plane (a height at `p`).
fn facets(p: vec2<f32>) -> f32 {
  let g = p * vec2<f32>(15.0, 10.0);
  let i = floor(g);
  var best = 9.0;
  var id = i;
  var at = i;
  for (var y = -1; y <= 1; y = y + 1) {
    for (var x = -1; x <= 1; x = x + 1) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = c + vec2<f32>(hash2(c), hash2(c + 7.3));
      let d = length(g - o);
      if (d < best) {
        best = d;
        id = c;
        at = o;
      }
    }
  }
  let tilt = vec2<f32>(hash2(id + 1.1), hash2(id + 2.2)) - 0.5;
  return dot(g - at, tilt) * 0.05;
}

// The rock's beds: where in its bed a point is (0 at the lip, rising to 1 under the next), and whether
// the bed holds out there as a ledge (0..1). Few and long: a ledge runs a good way across the face.
fn beds(p: vec2<f32>) -> vec2<f32> {
  let by = p.y * 3.6 + 0.9 * fbm(vec2<f32>(p.x * 1.6, 2.0)) + 0.5 * p.x;
  let holds = smoothstep(0.5, 0.62, noise2(vec2<f32>(p.x * 3.2, floor(by) * 5.1)));
  return vec2<f32>(fract(by), holds);
}

// The carved relief of the rock face: height at a point (s units), for its light. The Königssee's
// limestone stands in great bedded slabs: buttresses and gullies running down it, benches where a bed
// juts and dips to the north, each carved in the plaster with a chisel.
fn relief(p: vec2<f32>) -> f32 {
  let warp = 0.3 * fbm(vec2<f32>(p.y * 1.2, 3.0));
  let buttress = smoothstep(0.2, 0.85, fbm(vec2<f32>((p.x + warp) * 2.6, p.y * 0.3 + 4.0)));
  let rib = 1.0 - abs(2.0 * fbm(vec2<f32>((p.x + warp) * 8.0, p.y * 0.7)) - 1.0);
  // the beds: short jutting lips, each sloping back above it, dipping, only where the bed holds
  let bed = beds(p);
  let b = bed.x;
  let bench = smoothstep(0.0, 0.12, b) * (1.0 - b) * bed.y;
  // a few gullies where water runs
  let gully = 1.0 - smoothstep(0.0, 0.08, abs(fbm(vec2<f32>(p.x * 2.0 + warp, p.y * 0.25 + 9.0)) - 0.5));
  return 1.0 * buttress + 0.12 * rib + 0.08 * bench - 0.12 * gully + 0.25 * facets(p) + 0.025 * fbm(p * 40.0);
}

// A fir of bristle, its foot at the origin of `q` (s units), `h` tall and `w` wide at its foot, in `tiers`
// of boughs, leaning a little: its coverage and how lit it is (its left, toward the lamp).
fn fir(q: vec2<f32>, h: f32, w: f32, tiers: f32, lean: f32, seed: f32) -> vec2<f32> {
  let y = q.y / h;
  if (y < -0.1 || y > 1.0) {
    return vec2<f32>(0.0);
  }
  let x = q.x - lean * q.y;
  if (y < 0.0) {
    return vec2<f32>(step(abs(x), w * 0.08), 0.2);
  }
  let tier = fract(y * tiers + 0.3);
  let bough = 0.5 + 0.5 * (1.0 - tier);
  let ragged = 0.8 + 0.4 * noise2(vec2<f32>(y * 30.0 + seed, step(0.0, x) * 3.0 + seed));
  let hw = w * (1.0 - y) * bough * ragged;
  return vec2<f32>(step(abs(x), hw), 0.5 + 0.5 * clamp(-x / max(hw, 1e-4), -1.0, 1.0));
}

// A beech's round crown of tufted wool, its foot at the origin of `q`.
fn beech(q: vec2<f32>, h: f32, seed: f32) -> vec2<f32> {
  var cover = 0.0;
  var lit = 0.0;
  for (var i = 0; i < 3; i = i + 1) {
    let fi = f32(i);
    let c = vec2<f32>((hash2(vec2<f32>(seed, fi)) - 0.5) * 0.5 * h, h * (0.45 + 0.25 * hash2(vec2<f32>(fi, seed))));
    let r = h * (0.28 + 0.12 * hash2(vec2<f32>(seed + fi, 3.0)));
    let d = length(q - c) / r;
    let tuft = 0.9 + 0.2 * noise2(q / h * 14.0 + seed);
    if (d < tuft) {
      cover = 1.0;
      lit = 0.5 + 0.5 * clamp(-(q.x - c.x) / r + 0.6 * (q.y - c.y) / r, -1.0, 1.0);
    }
  }
  return vec2<f32>(cover, lit);
}

// The forest on the slope: firs of bristle and a few wool beeches, each made by hand and stuck in the
// set's slope in rows, no two alike, thick in places and thin in others; the lower in front. Its grey,
// whether a tree is there (1/0), and that tree's own draw (0..1: where the bare rock ends, whether this
// tree was stuck in front of it), and where its foot is.
struct Forest { grey: f32, cover: f32, draw: f32, foot: vec2<f32> };

fn forest_at(s: vec2<f32>, seed: f32) -> Forest {
  var col = 0.05 + 0.03 * noise2(s * 40.0);
  var cover = 0.0;
  var draw = 1.0;
  var at = s;
  for (var layer = 0; layer < 2; layer = layer + 1) {
    let lf = f32(layer);
    let sc = select(vec2<f32>(34.0, 15.0), vec2<f32>(48.0, 21.0), layer == 1);
    let g = s * sc + vec2<f32>(lf * 0.37, lf * 0.5);
    let gi = floor(g);
    for (var k = 0; k <= 2; k = k + 1) {
      for (var dx = -1; dx <= 1; dx = dx + 1) {
        let c = gi + vec2<f32>(f32(dx), -f32(k));
        let hs = hash2(c + vec2<f32>(seed, 2.0 + lf));
        let thick = 0.45 + 0.5 * noise2(c * 0.17 + lf * 3.0);
        if (hash2(c + vec2<f32>(4.4, lf)) > thick) {
          continue;
        }
        let foot = (c + vec2<f32>(hash2(c + 0.3), 0.5 * hash2(c + 9.0))) / sc;
        let h = (1.1 + 1.9 * hs * hs) / sc.y;
        let q = s - foot;
        var t = vec2<f32>(0.0);
        let kind = hash2(c + vec2<f32>(7.7, lf));
        if (kind < 0.1) {
          t = beech(q, h * 0.8, hs * 31.0);
        } else {
          let w = h * (0.26 + 0.18 * hash2(c + 5.5));
          let tiers = 3.0 + floor(4.0 * hash2(c + 6.6));
          t = fir(q, h, w, tiers, (hash2(c + 8.8) - 0.5) * 0.25, hs * 17.0);
        }
        if (t.x > 0.0) {
          let grey = select(0.09 + 0.1 * hash2(c + 1.7), 0.13 + 0.06 * hs, kind < 0.1);
          col = grey * (0.55 + 0.75 * t.y) * (0.85 + 0.3 * noise2(q * 900.0));
          cover = 1.0;
          draw = hash2(c + vec2<f32>(lf * 5.0, 12.9));
          at = foot;
        }
      }
    }
  }
  var o: Forest;
  o.grey = col;
  o.cover = cover;
  o.draw = draw;
  o.foot = at;
  return o;
}

// How bare the rock is at `p` (1 deep in the great face, 0 in the forest): the face, the forest closing
// round it on the right and above.
fn bare_at(p: vec2<f32>, yw: f32, top: f32) -> f32 {
  let lft = -0.72 + 0.3 * (fbm(vec2<f32>(p.y * 3.0, 5.0)) - 0.5) + 0.2 * (p.y - yw);
  let rgt = 0.2 + 0.35 * (fbm(vec2<f32>(p.y * 2.6, 8.0)) - 0.5) + 0.08 * sin(p.y * 9.0) - 0.3 * (p.y - yw);
  let up = top - 0.28 * fbm(vec2<f32>(p.x * 3.0, 6.0));
  return smoothstep(lft, lft + 0.12, p.x) * (1.0 - smoothstep(rgt - 0.24, rgt + 0.04, p.x)) * (1.0 - smoothstep(up - 0.16, up, p.y));
}

fn shade(px: vec2<f32>) -> vec4<f32> {
  let half_h = u.size.y * 0.5;
  let s = vec2<f32>((px.x - u.size.x * 0.5) / half_h, -(px.y - half_h) / half_h);
  let yw = u.k.x;
  let top = crest(s.x);
  if (s.y > top) {
    // the painted backdrop: sky in thin distemper, brushed, and a far grey mountain
    var sky = 0.80 + 0.12 * (s.y - 0.7) - 0.05 * fbm(vec2<f32>(s.x * 3.0, s.y * 9.0));
    let peak = 0.84 + 0.13 * exp(-sq((s.x + 0.55) / 0.22)) + 0.025 * fbm(vec2<f32>(s.x * 6.0, 1.0));
    if (s.y < peak) {
      let snow = smoothstep(peak - 0.05, peak - 0.01, s.y) * step(0.5, fbm(vec2<f32>(s.x * 30.0, s.y * 12.0)) + 0.15);
      sky = mix(0.6 + 0.06 * fbm(s * 20.0), 0.86, snow * 0.7);
    }
    return vec4<f32>(vec3<f32>(sky), 1.0);
  }
  if (s.y < yw - 0.003) {
    // under the waterline the set has only the dark of the tank
    return vec4<f32>(vec3<f32>(0.04), 1.0);
  }
  // the wall: lit by the studio's key lamp from the upper left
  let e = 0.002;
  let h = relief(s);
  let hx = relief(s + vec2<f32>(e, 0.0)) - h;
  let hy = relief(s + vec2<f32>(0.0, e)) - h;
  let n = normalize(vec3<f32>(-hx / e * 0.2, -hy / e * 0.16, 1.0));
  let l = normalize(vec3<f32>(-0.55, 0.6, 0.58));
  let lit = 0.2 + 0.85 * max(dot(n, l), 0.0);
  // the limestone's paint: pale, with dark streaks run down from the ledges (black water stains)
  let streak = smoothstep(0.5, 0.75, fbm(vec2<f32>(s.x * 24.0 + 2.0 * fbm(vec2<f32>(s.y * 2.0, 1.0)), s.y * 0.7 + 3.0)));
  var albedo = 0.58 - 0.36 * streak - 0.2 * (fbm(s * 3.0) - 0.5) - 0.1 * fbm(s * 11.0);
  // each ledge: the shadow it throws down the face below its lip, and its top catching the lamp
  let bed = beds(s);
  let under = smoothstep(0.78, 0.97, bed.x) * bed.y;
  let top_lit = smoothstep(0.04, 0.1, bed.x) * (1.0 - smoothstep(0.16, 0.36, bed.x)) * bed.y;
  albedo = albedo * (1.0 - 0.3 * under) + 0.2 * top_lit;
  // where the rock is bare: one great face, the forest closing round it on the right and above
  let bare_far = bare_at(s, yw, top);
  let forest3 = forest_at(s, u.k.y);
  let forest = forest3.grey;
  // the forest's edge is trees, not a shape: across a broad band, the firs nearer the forest are stuck
  // in front of the rock, the ones nearer the face left out, so the edge is broken tree by tree
  let foot = forest3.foot;
  let tree_in_front = forest3.cover * step(bare_at(foot, yw, crest(foot.x)), 1.0 - forest3.draw);
  let floor_shows = 1.0 - smoothstep(0.25, 0.55, bare_far);
  let bare = (1.0 - tree_in_front) * (1.0 - floor_shows * (1.0 - forest3.cover));
  // a few firs stuck in the face where a ledge holds them
  let fc = vec2<f32>(s.x * 40.0, s.y * 22.0);
  let fi = floor(fc);
  let ledge = smoothstep(0.6, 0.7, fbm(vec2<f32>(s.x * 6.0, s.y * 4.0) + 11.0));
  if (ledge > 0.0 && hash2(fi + vec2<f32>(u.k.y, 0.0)) > 0.55) {
    let fh = (0.5 + 0.7 * hash2(fi + 2.0)) / 22.0;
    let ft = fir(s - (fi + vec2<f32>(0.2 + 0.6 * hash2(fi + 0.3), 0.1)) / vec2<f32>(40.0, 22.0), fh, fh * 0.35, 3.0, 0.1 * (hash2(fi + 4.0) - 0.5), fi.x);
    albedo = mix(albedo, 0.08 + 0.12 * ft.y, ft.x * ledge);
  }
  // (the forest stands in front of the face: the rock's relief doesn't light it)
  // the wet foot of the rock and the forest's shadow under the crest
  albedo = albedo * mix(0.55, 1.0, smoothstep(yw, yw + 0.03, s.y));
  albedo = albedo * mix(0.7, 1.0, smoothstep(0.0, 0.08, top - s.y));
  var grey = mix(forest, albedo * lit, bare);
  // the cotton wool along the waterline: puffs, brightest where the lamp catches their tops
  let m = fbm(vec2<f32>(s.x * 7.0, (s.y - yw) * 26.0));
  let tall = 0.05 + 0.07 * fbm(vec2<f32>(s.x * 2.2, 4.0));
  let band = 1.0 - smoothstep(0.0, tall, s.y - yw);
  let wool = smoothstep(0.38, 0.6, m * (0.45 + 0.8 * band)) * band;
  grey = mix(grey, 0.78 + 0.12 * fbm(s * 90.0), wool * 0.85);
  return vec4<f32>(vec3<f32>(grey), 1.0);
}
