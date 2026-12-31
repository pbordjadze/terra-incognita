// The papers on the stand: each piece's sheet (its grey, its fibre, one sheet a little unlike the
// next) and what was inked on it before it was cut. Everything is a grey: orthochromatic stock saw only
// grey, and the print's tint (print.wgsl) is laid over all of it.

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
  @location(2) @interpolate(flat) alpha: f32,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.look = v.look;
  o.alpha = v.alpha.x;
  return o;
}

fn h2(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn h22(q: vec2<f32>) -> vec2<f32> {
  return vec2<f32>(h2(q), h2(q + vec2<f32>(19.19, 7.31)));
}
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

// distance to the nearest cell edge of a jittered grid of cells `cell` points across, and the cell's id
fn cells(q: vec2<f32>, cell: f32, seed: f32) -> vec3<f32> {
  let g = q / cell;
  let i = floor(g);
  var d1 = 9.0;
  var d2 = 9.0;
  var id = vec2<f32>(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let n = i + vec2<f32>(f32(x), f32(y));
      let c = n + 0.15 + 0.7 * h22(n + seed);
      let d = length(g - c);
      if (d < d1) { d2 = d1; d1 = d; id = n; } else if (d < d2) { d2 = d; }
    }
  }
  return vec3<f32>((d2 - d1) * 0.5 * cell, h2(id + seed), 0.0);
}

// cotton sheeting: threads both ways, faint
fn weave(q: vec2<f32>, aa: f32) -> f32 {
  let a = stroke(abs(fract(q.x / 2.2) - 0.5) * 2.2, 0.5, aa);
  let b = stroke(abs(fract(q.y / 2.2) - 0.5) * 2.2, 0.5, aa);
  return max(a, b) * 0.25 * (0.6 + 0.4 * vnoise(q * 0.05));
}

// the alley's flagstones: joints brushed in ink, broken here and there, and grit
fn stones(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let c = cells(q, 52.0, seed);
  let joint = stroke(c.x, 1.0 + 0.6 * vnoise(q * 0.05), aa) * step(0.2, vnoise(q * 0.03 + seed));
  let g = q / 3.7;
  let i = floor(g);
  let grit = step(0.93, h2(i + seed)) * stroke(length(fract(g) - 0.5) * 3.7, 0.9, aa);
  return max(joint, grit * 0.6) + c.y * 0.0;
}

// wood: the grain's lines along the stave, wavering
fn grain(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let y = q.y + 2.5 * vnoise(vec2<f32>(q.x * 0.03, q.y * 0.2) + seed);
  return stroke(abs(fract(y / 4.2) - 0.5) * 4.2, 0.45, aa) * smoothstep(0.3, 0.6, vnoise(q * vec2<f32>(0.05, 0.3)));
}

// kasuri: rows of small crosses, their ends blurred as a resist-dyed thread's are
fn kasuri(q: vec2<f32>, aa: f32) -> f32 {
  let cell = 9.0;
  let row = floor(q.y / cell);
  let p = vec2<f32>(fract((q.x + row * cell * 0.5) / cell) - 0.5, fract(q.y / cell) - 0.5) * cell;
  let arm = 2.6 * (0.7 + 0.3 * h2(floor(q / cell)));
  let h = stroke(abs(p.y), 1.1, aa) * step(abs(p.x), arm);
  let v = stroke(abs(p.x), 1.1, aa) * step(abs(p.y), arm);
  return max(h, v) * 0.85;
}

// twisted rope: short strokes all leaning one way
fn rope(q: vec2<f32>, aa: f32) -> f32 {
  let d = abs(fract((q.x + q.y * 0.9) / 3.0) - 0.5) * 3.0;
  return stroke(d, 0.7, aa);
}

// cast iron: the sand mould's pitting
fn iron(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let g = q / 2.3;
  let i = floor(g);
  let on = step(0.75, h2(i + seed));
  return on * stroke(length(fract(g) - 0.5) * 2.3, 0.7, aa) * 0.5;
}

fn stripes(q: vec2<f32>, aa: f32) -> f32 {
  return stroke(abs(fract(q.x / 7.0) - 0.5) * 7.0, 2.2, aa);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let seed = i.look.w;
  let kind = i32(i.look.y + 0.5);
  // the sheet: its own grey, a slight mottle and the paper's fibre
  var tone = i.look.x + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.03;
  tone += (vnoise(q * 0.06 + seed) - 0.5) * 0.035 + (vnoise(q * 0.9 + seed * 3.0) - 0.5) * 0.025;
  var ink = 0.0;
  if (kind == 1) { ink = weave(q, aa); }
  else if (kind == 2) { ink = stones(q, aa, seed); }
  else if (kind == 3) { ink = grain(q, aa, seed); }
  else if (kind == 4) { ink = kasuri(q, aa); }
  else if (kind == 5) { ink = rope(q, aa); }
  else if (kind == 6) { ink = iron(q, aa, seed); }
  else if (kind == 7) { ink = stripes(q, aa); }
  // ink on a dark sheet is white (chalky gofun), on a light one sumi black
  let inkc = select(0.06, 0.9, tone < 0.35);
  let c = mix(tone, inkc, clamp(ink * i.look.z, 0.0, 1.0));
  let a = clamp(i.alpha, 0.0, 1.0);
  return vec4<f32>(vec3<f32>(c) * a, a);
}
