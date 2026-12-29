// The papers on the stand: each piece's sheet (its grey, its fibre, one sheet a little unlike the next)
// and what was drawn on it in pen before it was cut. The black-and-white camera saw only the grey: it goes
// in red. The dye the colourist will brush over the piece on the print goes in green (its number over 16),
// the sheen of wet things in blue. A shadow darkens only the grey (its pipeline writes red alone).

struct U { size: vec2<f32>, ppp: f32, drawing: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) look: vec4<f32>,
  @location(3) alpha: vec2<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) @interpolate(flat) look: vec4<f32>,
  @location(2) @interpolate(flat) alpha: vec2<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.look = v.look;
  o.alpha = v.alpha;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = fract(q);
  let s = f * f * (3.0 - 2.0 * f);
  let a = h2(i);
  let b = h2(i + vec2<f32>(1.0, 0.0));
  let c = h2(i + vec2<f32>(0.0, 1.0));
  let d = h2(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// a line of ink `w` points wide at distance `d` points, antialiased over `aa`
fn stroke(d: f32, w: f32, aa: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w * 0.5 + aa, d); }

fn hatch(q: vec2<f32>, aa: f32) -> f32 {
  let d = abs(fract((q.x + q.y * 0.35) / 3.6) - 0.5) * 3.6;
  return stroke(d, 0.5, aa) * (0.6 + 0.4 * vnoise(q * 0.05));
}

// the current's ripples: short pen strokes across the flow, in staggered rows
fn ripple(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let row = floor(q.y / 9.0);
  let yy = (fract(q.y / 9.0) - 0.5) * 9.0 + 1.2 * sin(q.x * 0.25 + row);
  let cell = floor((q.x + row * 7.3) / 16.0);
  let xx = fract((q.x + row * 7.3) / 16.0) * 16.0;
  let len = 5.0 + 5.0 * h2(vec2<f32>(row, cell) + seed);
  let on = step(0.35, h2(vec2<f32>(cell, row * 3.1) + seed));
  let along = max(max(-xx, xx - len), 0.0);
  return on * stroke(length(vec2<f32>(along, yy)), 0.55, aa);
}

fn planks(q: vec2<f32>, aa: f32) -> f32 {
  let d = abs(fract(q.y / 3.0) - 0.5) * 3.0;
  return stroke(d, 0.45, aa) * 0.8;
}

fn needles(q: vec2<f32>, aa: f32) -> f32 {
  let x = abs(q.x);
  let d = abs(fract((q.y - x * 0.9) / 2.6) - 0.5) * 2.6;
  return stroke(d, 0.45, aa) * 0.7;
}

// river ice: a faint net of old cracks and the grain of refrozen slush
fn crust(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let g = q / 22.0;
  let i = floor(g);
  var d1 = 9.0;
  var d2 = 9.0;
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let n = i + vec2<f32>(f32(x), f32(y));
      let c = n + 0.15 + 0.7 * vec2<f32>(h2(n + seed), h2(n + seed + 5.3));
      let d = length(g - c);
      if (d < d1) { d2 = d1; d1 = d; } else if (d < d2) { d2 = d; }
    }
  }
  let edge = (d2 - d1) * 0.5 * 22.0;
  return stroke(edge, 0.35, aa) * step(0.55, vnoise(q * 0.05 + seed)) * 0.3;
}

// the paper itself: short fibres lying along the sheet's grain, a coarser cloud of pulp, and flecks of
// bark and rag pressed in, all big enough to read at a phone's size
fn fibre(q: vec2<f32>, seed: f32) -> f32 {
  let a = seed * 2.3;
  let r = vec2<f32>(cos(a) * q.x + sin(a) * q.y, -sin(a) * q.x + cos(a) * q.y);
  let streak = vnoise(vec2<f32>(r.x * 0.14, r.y * 1.3) + seed) - 0.5;
  let pulp = vnoise(r * 0.3 + seed * 1.7) - 0.5;
  let g = floor(q / 5.0);
  let h = h2(g + seed * 0.37);
  let c = (g + 0.2 + 0.6 * vec2<f32>(h2(g + seed), h2(g - seed))) * 5.0;
  let fleck = (1.0 - smoothstep(0.35, 0.9, length(q - c))) * (step(0.94, h) * -0.16 + step(h, 0.03) * 0.1);
  return streak * 0.085 + pulp * 0.05 + fleck;
}

fn dots(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let g = q / 3.4;
  let i = floor(g);
  let c = (i + 0.25 + 0.5 * vec2<f32>(h2(i + seed), h2(i + seed + 2.0))) * 3.4;
  let on = step(0.45, h2(i * 1.7 + seed));
  return on * stroke(length(q - c), 0.8, aa) * 0.7;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let seed = i.look.w;
  let kind = i32(i.look.y + 0.5);
  var tone = i.look.x + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.03;
  tone += (vnoise(q * 0.05 + seed) - 0.5) * 0.05 + fibre(q, seed);
  var ink = 0.0;
  if (kind == 1) { ink = hatch(q, aa); }
  else if (kind == 2) { ink = ripple(q, aa, seed); }
  else if (kind == 3) { ink = planks(q, aa); }
  else if (kind == 4) { ink = needles(q, aa); }
  else if (kind == 5) { ink = crust(q, aa, seed); }
  else if (kind == 6) { ink = dots(q, aa, seed); }
  // ink is darker than the paper under it, and darkest on the light sheets
  let c = mix(tone, tone * 0.25, clamp(ink, 0.0, 1.0));
  return vec4<f32>(clamp(c, 0.0, 1.0), i.look.z / 16.0, i.alpha.y, 1.0);
}

// a shadow: the lamps' light kept off what lies under the piece (only the grey is written)
@fragment fn fs_shadow(i: VO) -> @location(0) vec4<f32> {
  return vec4<f32>(0.0, 0.0, 0.0, i.alpha.x);
}
