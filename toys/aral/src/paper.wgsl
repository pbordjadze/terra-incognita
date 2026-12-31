// The pieces on the stand: each piece's coloured sheet (its colour a little unlike the next sheet's, its
// mottle and fibre) and the few pen marks inked on it before it was cut.

struct U { size: vec2<f32>, ppp: f32, drawing: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) col: vec4<f32>,
  @location(3) ink: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) @interpolate(flat) col: vec4<f32>,
  @location(2) @interpolate(flat) ink: vec4<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.col = v.col;
  o.ink = v.ink;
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

fn stroke(d: f32, w: f32, aa: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w * 0.5 + aa, d); }

fn plates(q: vec2<f32>, aa: f32) -> f32 {
  let seam = stroke(abs(fract(q.x / 9.0) - 0.5) * 9.0, 0.5, aa);
  let rivet = stroke(length(vec2<f32>((fract(q.x / 3.0) - 0.5) * 3.0, (fract(q.y / 4.0) - 0.5) * 4.0)), 0.9, aa);
  return max(seam, rivet * 0.6);
}

fn stipple(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let g = q / 3.2;
  let i = floor(g);
  let c = (i + 0.25 + 0.5 * vec2<f32>(h2(i + seed), h2(i + seed + 4.0))) * 3.2;
  let on = step(0.45, h2(i + 7.7 + seed));
  return on * stroke(length(q - c), 1.3, aa);
}

fn hatch(q: vec2<f32>, aa: f32) -> f32 {
  return stroke(abs(fract(q.x / 3.5) - 0.5) * 3.5, 0.6, aa);
}

fn streaks(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let row = floor(q.y / 3.0);
  let on = step(fract((q.x * 0.11 + h2(vec2<f32>(row, seed)) * 7.0)), 0.35);
  return stroke(abs(fract(q.y / 3.0) - 0.5) * 3.0, 0.5, aa) * on;
}

fn rust(q: vec2<f32>, seed: f32) -> f32 {
  return smoothstep(0.55, 0.75, vnoise(q * 0.22 + seed) * 0.7 + vnoise(q * 0.9 + seed) * 0.3);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let seed = i.ink.z;
  let kind = i32(i.ink.x + 0.5);
  var c = i.col.rgb * (1.0 + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.06);
  c = c * (1.0 + (vnoise(q * 0.08 + seed) - 0.5) * 0.07 + (vnoise(q * 0.9 + seed * 3.0) - 0.5) * 0.04);
  var ink = 0.0;
  var light = 0.0;
  if (kind == 1) { ink = plates(q, aa); }
  else if (kind == 2) { light = stipple(q, aa, seed); }
  else if (kind == 3) { ink = hatch(q, aa); }
  else if (kind == 4) { light = streaks(q, aa, seed); }
  else if (kind == 5) { c = mix(c, vec3<f32>(0.45, 0.17, 0.08), rust(q, seed) * i.ink.y); }
  if (kind != 5) {
    c = mix(c, vec3<f32>(0.08, 0.07, 0.06), clamp(ink * i.ink.y, 0.0, 1.0));
    c = mix(c, vec3<f32>(0.97, 0.96, 0.92), clamp(light * i.ink.y, 0.0, 1.0));
  }
  let a = clamp(i.col.a, 0.0, 1.0);
  return vec4<f32>(c * a, a);
}
