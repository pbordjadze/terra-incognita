// The cloth, painted once at the screen's own resolution: water-based paint on cotton sheeting, as the
// whaling panorama was. The design (sky, haze, the island's cliffs, the sea) is laid in as an underpainting,
// then painted over in strokes of a loaded brush, each one stroke of a single colour taken from the design
// where the brush came down, its bristles showing along it: long flat strokes in the sky, short upright
// ones down the cliffs, dabs on the sea that grow toward the front. The town, the forts, the battery and
// the ships go on last with a small brush. Then what the tour did to the cloth: stains, the creases of
// its rolling, a sewn seam.
struct BU { v: array<vec4<f32>, 4> };
@group(0) @binding(0) var<uniform> b: BU;

// One brush stroke under a point: where its brush came down (cloth units), how much of the point it
// covers, its bristles' grooves there, its own shade, and how near its edge the point is.
struct Stroke { at: vec2<f32>, cover: f32, hair: f32, shade: f32, edge: f32 };

// A layer of strokes on a jittered grid turned to `ang`, each about `len` long and `wid` wide; of the
// strokes reaching `p`, the one laid last. Each is turned up to `turn` (radians) its own way. `keep` picks the strokes by the region their brush came down in (below 0, all of them).
fn strokes(p: vec2<f32>, ang: f32, turn: f32, len: f32, wid: f32, seed: f32, keep: i32) -> Stroke {
  let d = vec2<f32>(cos(ang), sin(ang));
  let n = vec2<f32>(-d.y, d.x);
  let q = vec2<f32>(dot(p, d) / len, dot(p, n) / wid);
  let cs = vec2<f32>(0.7, 1.3);
  let base = floor(q / cs);
  var best = Stroke(p, 0.0, 0.0, 0.0, 1.0);
  var top = -1.0;
  for (var j = -2; j <= 2; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let id = base + vec2<f32>(f32(i), f32(j));
      let h = hash22(id + seed);
      let h2 = hash22(id + seed + 13.7);
      let c = (id + 0.5 + (h - 0.5) * vec2<f32>(0.8, 0.6)) * cs;
      let l = 0.55 + 0.45 * h2.y;
      let u = (q.x - c.x) / l + 0.5;
      if (u < 0.0 || u > 1.0) {
        continue;
      }
      // each stroke turned a little its own way, and bowed
      let tw = (h2.x - 0.5) * 2.0 * turn * len / wid;
      let v = (q.y - c.y) - (q.x - c.x) * tw + 0.12 * sin(u * 3.0 + h.x * 6.0);
      // round where the brush is set down, thinning and splitting into its hairs as it runs dry
      let hw = 0.5 * pow(max(4.0 * u * (1.0 - u), 0.0), 0.3) * (1.0 - 0.4 * u) * (0.75 + 0.25 * h.y);
      let hair = noise2(vec2<f32>(v * 11.0 + h.x * 40.0, u * 1.2 + h.y * 9.0));
      let e = abs(v) / max(hw, 0.001);
      let dry = ss(0.55, 1.0, u) * 0.8;
      let cov = (1.0 - ss(0.6, 1.0, e + 0.3 * (hair - 0.5))) * ss(dry - 0.1, dry + 0.05, hair);
      let order = hash2(id + seed + 5.1);
      if (cov > 0.02 && order > top) {
        let at = c.x * len * d + c.y * wid * n;
        if (keep < 0 || region(at) == keep || (keep == 9 && region(at) >= 2 && region(at) <= 3)) {
          top = order;
          best = Stroke(at, cov, hair, h2.x * 2.0 - 1.0, e);
        }
      }
    }
  }
  return best;
}

// 0 the sky, 1 the far peaks, 2 the valleys and the land behind, 3 the near cliffs, 4 the sea.
fn region(p: vec2<f32>) -> i32 {
  let up = HZ - p.y;
  if (up < 0.0) {
    return 4;
  }
  if (up < main_h(p.x)) {
    return 3;
  }
  if (up < back_h(p.x)) {
    return 2;
  }
  if (up < far_h(p.x)) {
    return 1;
  }
  return 0;
}

fn sky(p: vec2<f32>) -> vec3<f32> {
  let top = vec3<f32>(0.47, 0.6, 0.76);
  let low = vec3<f32>(0.94, 0.88, 0.78);
  var c = mix(top, low, ss(0.02, HZ, p.y));
  // streaks of cloud: salmon low, grey-blue high, and the trade-wind cloud sitting on the peaks
  let n = fbm(vec2<f32>(p.x * 2.4, p.y * 13.0));
  let streak = ss(0.5, 0.66, n);
  c = mix(c, mix(vec3<f32>(0.62, 0.67, 0.78), vec3<f32>(0.95, 0.74, 0.66), ss(0.1, 0.3, p.y)), streak * 0.8);
  let cap = fbm(vec2<f32>(p.x * 4.0, p.y * 8.0) + 3.0) - 6.0 * abs(p.y - 0.16) - 0.7 * (1.0 - bump(p.x, 0.8, 0.45));
  let puff = ss(0.16, 0.3, cap);
  c = mix(c, mix(vec3<f32>(0.99, 0.96, 0.92), vec3<f32>(0.66, 0.68, 0.76), ss(0.1, 0.22, p.y)), puff);
  return c;
}

fn far(p: vec2<f32>) -> vec3<f32> {
  let up = (HZ - p.y) / far_h(p.x);
  let lit = ss(0.35, 0.65, noise2(vec2<f32>(p.x * 22.0, p.y * 6.0)));
  let g = mix(vec3<f32>(0.42, 0.55, 0.45), vec3<f32>(0.6, 0.7, 0.6), lit);
  return mix(g, vec3<f32>(0.78, 0.8, 0.84), 0.3 + 0.2 * up);
}

fn back(p: vec2<f32>) -> vec3<f32> {
  let up = clamp((HZ - p.y) / max(back_h(p.x), 0.01), 0.0, 1.0);
  let n = noise2(p * vec2<f32>(60.0, 40.0));
  let scrub = mix(vec3<f32>(0.62, 0.5, 0.34), vec3<f32>(0.38, 0.5, 0.32), ss(0.3, 0.9, up + 0.4 * (n - 0.5)));
  return mix(scrub, vec3<f32>(0.8, 0.79, 0.76), 0.14);
}

fn cliffs(p: vec2<f32>) -> vec3<f32> {
  let h = main_h(p.x);
  let up = clamp((HZ - p.y) / max(h, 0.01), 0.0, 1.0);
  let slope = (main_h(p.x + 0.004) - main_h(p.x - 0.004)) / 0.008;
  // the lava's beds lying nearly level, each its own colour: rust, ochre, purple-grey, the dark of basalt
  let bed = (HZ - p.y) * 70.0 + 2.0 * fbm(vec2<f32>(p.x * 6.0, p.y * 3.0)) + p.x * 3.0;
  let k = hash2(vec2<f32>(floor(bed), 3.0));
  var rock = vec3<f32>(0.62, 0.36, 0.24);
  if (k < 0.25) {
    rock = vec3<f32>(0.45, 0.33, 0.33);
  } else if (k < 0.45) {
    rock = vec3<f32>(0.7, 0.5, 0.3);
  } else if (k < 0.6) {
    rock = vec3<f32>(0.33, 0.25, 0.23);
  } else if (k < 0.8) {
    rock = vec3<f32>(0.56, 0.4, 0.33);
  }
  // the faces turned to the light, the gullies in shadow running down, the grey-green scrub on the tops
  let face = clamp(-slope * 0.8, -1.0, 1.0);
  // the gullies wander down the faces, each its own width, none on a ruled spacing
  let gx = p.x * 75.0 + 2.6 * noise2(p * vec2<f32>(18.0, 11.0)) + 1.3 * noise2(p * vec2<f32>(60.0, 25.0));
  let gully = ss(0.68, 0.86, noise2(vec2<f32>(gx, p.y * 5.0 + 0.4 * gx))) * (0.4 + 0.6 * noise2(p * vec2<f32>(25.0, 4.0)));
  // the Barn's dark basalt, ribbed with upright grooves; Flagstaff green higher up its rounded top
  let barn = 1.0 - ss(0.16, 0.22, p.x);
  rock = mix(rock, vec3<f32>(0.3, 0.26, 0.26) * (0.8 + 0.4 * noise2(vec2<f32>(p.x * 160.0, p.y * 4.0))), barn * 0.8);
  var c = rock * (1.0 + 0.22 * face) * (1.0 - 0.24 * gully);
  let green = 0.3 * bump(p.x, 0.29, 0.07);
  let scrub = ss(0.78 - green, 0.92 - green, up + 0.1 * (noise2(p * 90.0) - 0.5));
  c = mix(c, mix(vec3<f32>(0.5, 0.52, 0.36), vec3<f32>(0.64, 0.6, 0.42), noise2(p * 50.0)), scrub);
  // the surf's white line where the cliffs stand in the sea
  let foam = ss(0.004, 0.0, HZ - p.y) * ss(0.35, 0.65, noise2(vec2<f32>(p.x * 90.0, p.y * 400.0)));
  c = mix(c, vec3<f32>(0.92, 0.93, 0.9), foam * 0.8);
  return mix(c, vec3<f32>(0.8, 0.78, 0.76), 0.08);
}

fn sea(p: vec2<f32>) -> vec3<f32> {
  let t = clamp((p.y - HZ) / (1.0 - HZ), 0.0, 1.0);
  let horizon = vec3<f32>(0.66, 0.7, 0.79);
  let mid = vec3<f32>(0.33, 0.51, 0.63);
  let near = vec3<f32>(0.15, 0.33, 0.47);
  var c = mix(mix(horizon, mid, ss(0.0, 0.3, t)), near, ss(0.3, 1.0, t));
  // rows of strokes, each row's dabs as long as the sea there is near: every dab a tapering stroke of a
  // loaded brush, its bristles showing along it
  let rows = 25.0 / (t + 0.25);
  c = c * (0.93 + 0.12 * noise2(vec2<f32>(p.x * 4.0, rows * 0.35)));
  for (var layer = 0; layer < 3; layer = layer + 1) {
    let lr = rows + 0.33 * f32(layer);
    let ri = floor(lr);
    let rt = 25.0 / (ri + 0.5) - 0.25;
    let len = 0.016 + 0.1 * clamp(rt, 0.0, 1.0);
    let wave = 0.18 * sin(p.x / len * 0.7 + ri * 1.7);
    let qx = p.x / len + hash2(vec2<f32>(ri, 4.0 + f32(layer))) * 50.0;
    let cell = floor(qx);
    let h = hash22(vec2<f32>(cell, ri + 9.0 * f32(layer)));
    let u = fract(qx) - 0.3 * h.x;
    let span = 0.35 + 0.6 * h.y;
    let along = clamp(u / span, 0.0, 1.0);
    let taper = sqrt(max(along * (1.0 - along) * 4.0, 0.0)) * step(u, span) * step(0.0, u);
    let across = fract(lr) - 0.5 + wave + (along - 0.5) * 0.3 * (h.x - 0.5);
    let half = (0.08 + 0.12 * h.y) * taper;
    let hairs = 0.65 + 0.35 * noise2(vec2<f32>(qx * 2.0, across * 60.0 + ri));
    let dab = (1.0 - ss(half * 0.4, half + 0.003, abs(across))) * hairs * step(0.01, half);
    let kind = hash2(vec2<f32>(cell, ri + 31.0 + f32(layer)));
    if (kind > 0.66) {
      c = mix(c, vec3<f32>(0.8, 0.86, 0.9), dab * (0.3 + 0.3 * t));
    } else if (kind < 0.2) {
      c = mix(c, c * 0.68, dab * 0.55);
    } else if (kind < 0.36) {
      c = mix(c, mix(c, vec3<f32>(0.2, 0.45, 0.48), 0.5), dab * 0.6);
    }
  }
  // the calm water in the cliffs' lee near shore, and their reflection in it
  c = mix(c, vec3<f32>(0.56, 0.6, 0.66), ss(0.035, 0.0, t) * 0.45);
  return c;
}

// The design, before the brush: the colour each region is laid in with.
fn design(p: vec2<f32>) -> vec3<f32> {
  switch region(p) {
    case 4: {
      return sea(p);
    }
    case 3: {
      return cliffs(p);
    }
    case 2: {
      return back(p);
    }
    case 1: {
      return far(p);
    }
    default: {
      return sky(p);
    }
  }
}

// A stroke laid over the colour beneath: its one colour, varied, the paint thicker at its edges, the
// grooves of its bristles.
fn lay(c: vec3<f32>, s: Stroke, k: f32) -> vec3<f32> {
  if (s.cover <= 0.0) {
    return c;
  }
  var paint = design(s.at) * (1.0 + 0.13 * s.shade * k) + vec3<f32>(0.03, 0.0, -0.03) * s.shade * k;
  paint = paint * (0.9 + 0.16 * s.hair) * (1.0 - 0.07 * ss(0.55, 0.95, s.edge));
  return mix(c, paint, s.cover);
}

// What the small brush paints over the design (the town, the forts, the battery, the ships, the boat,
// Egg Island): (colour, coverage).
fn details(p: vec2<f32>) -> vec4<f32> {
  var c = vec4<f32>(0.0);
  let up = HZ - p.y;
  if (up > 0.0) {
    c = over(c, town(p));
    c = over(c, ladder(p));
    c = over(c, knoll_fort(p));
  }
  c = over(c, munden(p));
  c = over(c, egg_island(p));
  c = over(c, ship(p, vec2<f32>(1.42, 0.432), 0.45, 2));
  c = over(c, ship(p, vec2<f32>(0.76, 0.456), 1.0, 3));
  c = over(c, whaleboat(p, vec2<f32>(1.1, 0.468), 1.0));
  return c;
}
fn over(c: vec4<f32>, x: vec4<f32>) -> vec4<f32> {
  return vec4<f32>(mix(c.rgb, x.rgb, x.a), max(c.a, x.a));
}

// The small brush's work: a thin underpainting of the pieces, then two layers of short strokes, each of
// one colour taken from the piece where its brush came down, so the edges are a brush's edges and the
// flat colours break into strokes.
fn small_brush(p: vec2<f32>, c0: vec3<f32>) -> vec3<f32> {
  // (the pieces all lie in this stretch of the cloth)
  if (p.x < 0.48 || p.x > 1.65 || p.y < 0.165 || p.y > 0.49) {
    return c0;
  }
  // the piece's outline as a brush leaves it, a little uneven
  let pj = p + (vec2<f32>(noise2(p * 2600.0), noise2(p * 2600.0 + 9.0)) - 0.5) * 0.0011;
  let d0 = details(pj);
  if (d0.a <= 0.0) {
    return c0;
  }
  // laid on with a loaded brush, its hairs dragging along the stroke
  let hair = bristle(p, vec2<f32>(1.0, 0.2), 0.006, 0.0009);
  var c = mix(c0, d0.rgb * (0.88 + 0.22 * hair), d0.a);
  // then strokes over it, each one colour taken from the piece where its brush came down
  let s = strokes(p, 0.15, 0.5, 0.009, 0.0022, 6.0, -1);
  if (s.cover > 0.0) {
    let d = details(s.at);
    let paint = d.rgb * (1.0 + 0.1 * s.shade) * (0.9 + 0.14 * s.hair);
    c = mix(c, paint, s.cover * d.a * d0.a * 0.55);
  }
  return c;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = i.uv * vec2<f32>(b.v[0].z, 1.0);
  var c = design(p);
  if (p.y < HZ) {
    c = lay(c, strokes(p, 0.02, 0.03, 0.18, 0.02, 1.0, 0), 0.4);
    c = lay(c, strokes(p, 0.08, 0.12, 0.06, 0.016, 2.0, 1), 0.6);
    c = lay(c, strokes(p, 1.4, 0.3, 0.03, 0.008, 3.0, 9), 1.2);
    c = lay(c, strokes(p, 0.15, 0.4, 0.018, 0.006, 4.0, 3), 1.4);
  } else {
    c = lay(c, strokes(p, 0.0, 0.04, 0.06, 0.007, 5.0, 4), 0.6);
  }
  // the small brush's work, its strokes showing too
  c = small_brush(p, c);
  // the distemper's chalk: pale, matte, a little uneven in its density
  c = mix(c, vec3<f32>(0.9, 0.88, 0.82), 0.04 + 0.05 * fbm(p * 18.0));
  // what years of touring did: brown stains, the creases where it was rolled, a sewn seam
  let stain = fbm(p * vec2<f32>(3.0, 5.0) + 11.0);
  c = c * (1.0 - 0.09 * ss(0.5, 0.75, stain) * vec3<f32>(0.6, 0.9, 1.3));
  let ck = p.x / 0.19;
  let xk = (floor(ck) + 0.5 + 0.3 * (hash2(vec2<f32>(floor(ck), 2.0)) - 0.5)) * 0.19 + 0.004 * sin(p.y * 9.0 + floor(ck));
  let dx = (p.x - xk) * 2400.0;
  let along = ss(0.55, 0.75, noise2(vec2<f32>(floor(ck) * 7.0, p.y * 30.0))) * ss(0.3, 0.6, noise2(vec2<f32>(floor(ck) * 3.0, p.y * 4.0)));
  c = c * (1.0 - 0.05 * along * exp(-dx * dx * 0.3) + 0.03 * along * exp(-(dx - 2.0) * (dx - 2.0) * 0.3));
  let seam = abs(p.y - 0.665) * 2600.0;
  c = c * (1.0 - 0.06 * exp(-seam * seam * 0.4) * (0.6 + 0.4 * step(0.5, fract(p.x * 420.0))));
  return vec4<f32>(c, 1.0);
}
