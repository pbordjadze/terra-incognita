// The papers on the stand: each piece's sheet (its grey, its fibre, one sheet a little unlike the
// next) and what was inked on it before it was cut, in the conventions of a geological section.
// Everything is a grey: the camera saw only grey.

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

fn clay(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let row = floor(q.y / 6.5);
  let yy = (fract(q.y / 6.5) - 0.5) * 6.5;
  let xx = fract((q.x + row * 5.3 + seed * 13.0) / 11.0) * 11.0;
  let len = 6.0 + 2.0 * h2(vec2<f32>(row, floor((q.x + row * 5.3) / 11.0)));
  let along = max(max(-xx, xx - len), 0.0);
  return stroke(length(vec2<f32>(along, yy)), 0.9, aa);
}

fn sand(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let g = q / 4.6;
  let i = floor(g);
  let j = h22(i + seed);
  let c = (i + 0.2 + 0.6 * j) * 4.6;
  let r = 0.45 + 0.4 * h2(i + 3.1);
  let on = step(0.3, h2(i + 7.7));
  return on * stroke(length(q - c), 2.0 * r, aa);
}

fn breccia(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let c = cells(q, 11.0, seed);
  let edge = stroke(c.x, 0.8, aa);
  let fill = step(0.7, c.y) * 0.45;
  let hatch = stroke(abs(fract((q.x + q.y) / 3.2) - 0.5) * 3.2, 0.35, aa) * 0.35;
  return max(max(edge, fill), hatch);
}

fn cracks(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let c = cells(q, 17.0, seed);
  let broken = step(0.25, vnoise(q * 0.09 + seed));
  return stroke(c.x, 0.7, aa) * broken;
}

fn gloss(q: vec2<f32>, seed: f32) -> f32 {
  let y = q.y + 3.0 * vnoise(q * vec2<f32>(0.02, 0.1) + seed);
  let line = 1.0 - smoothstep(0.0, 0.7, abs(fract(y / 5.5) - 0.5) * 5.5);
  let runs = smoothstep(0.55, 0.8, vnoise(vec2<f32>(q.x * 0.05, floor(y / 5.5)) + seed));
  return line * runs;
}

fn lines(q: vec2<f32>, aa: f32) -> f32 {
  let d = abs(fract((q.x * 0.7 - q.y) / 4.0) - 0.5) * 4.0;
  return stroke(d, 0.45, aa) * smoothstep(0.35, 0.6, vnoise(q * 0.04));
}

fn flame(q: vec2<f32>, aa: f32) -> f32 {
  let x = q.x + 4.0 * sin(q.y * 0.05);
  let d = abs(fract(x / 6.0) - 0.5) * 6.0;
  return stroke(d, 0.5, aa) * 0.5;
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
  var shine = 0.0;
  if (kind == 1) { ink = clay(q, aa, seed); }
  else if (kind == 2) { ink = sand(q, aa, seed); }
  else if (kind == 3) { ink = breccia(q, aa, seed); }
  else if (kind == 4) { ink = cracks(q, aa, seed); }
  else if (kind == 5) { shine = gloss(q, seed); }
  else if (kind == 6) { ink = lines(q, aa); }
  else if (kind == 7) { ink = flame(q, aa); }
  var c = mix(tone, 0.06, clamp(ink * i.look.z, 0.0, 1.0));
  c = mix(c, min(c + 0.38, 0.92), shine * i.look.z);
  let a = clamp(i.alpha, 0.0, 1.0);
  return vec4<f32>(vec3<f32>(c) * a, a);
}
