// The cards on the stand: each piece's card (its grey as orthochromatic film saw it, its fibre, one card
// a little unlike the next) and what was drawn on it in black line before it was cut, as Cristiani drew
// "in negative", black line on white. Everything is a grey: the camera saw only grey.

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

// the pen's stipple: dots on a jittered grid `g` points apart, some left out
fn stipple(q: vec2<f32>, aa: f32, seed: f32, g: f32, keep: f32) -> f32 {
  let i = floor(q / g);
  let j = h22(i + seed);
  let c = (i + 0.2 + 0.6 * j) * g;
  let r = 0.35 + 0.35 * h2(i + 3.1);
  let on = step(keep, h2(i + 7.7));
  return on * stroke(length(q - c), 2.0 * r, aa);
}

// hatching: fine slanted pen lines, broken where the pen lifted
fn lines(q: vec2<f32>, aa: f32) -> f32 {
  let d = abs(fract((q.x * 0.35 - q.y) / 3.2) - 0.5) * 3.2;
  return stroke(d, 0.45, aa) * smoothstep(0.3, 0.6, vnoise(q * 0.05));
}

// a petal's veins: lines running out from the heart (the sheet's origin)
fn veins(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let r = length(q);
  let a = atan2(q.y, q.x);
  let d = abs(fract(a * 20.0 / 6.2832 + seed) - 0.5) * r * 6.2832 / 20.0;
  return stroke(d, 0.4, aa) * smoothstep(1.5, 3.5, r) * 0.7;
}

// a leaf's midrib along the sheet's x, and side veins
fn leaf(q: vec2<f32>, aa: f32) -> f32 {
  let mid = stroke(abs(q.y), 0.5, aa);
  let side = stroke(abs(fract((q.x - abs(q.y) * 1.2) / 3.0) - 0.5) * 3.0, 0.3, aa) * 0.5;
  return max(mid, side);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let seed = i.look.w;
  let kind = i32(i.look.y + 0.5);
  // the card: its own grey, a slight mottle and the fibre
  var tone = i.look.x + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.03;
  tone += (vnoise(q * 0.06 + seed) - 0.5) * 0.035 + (vnoise(q * 0.9 + seed * 3.0) - 0.5) * 0.025;
  var ink = 0.0;
  if (kind == 1) { ink = stipple(q, aa, seed, 3.4, 0.8) * 0.55; }
  else if (kind == 2) { ink = lines(q, aa); }
  else if (kind == 3) { ink = veins(q, aa, seed); }
  else if (kind == 4) { ink = leaf(q, aa); }
  else if (kind == 5) { ink = stipple(q, aa, seed, 1.6, 0.25); }
  let c = mix(tone, 0.06, clamp(ink * i.look.z, 0.0, 1.0));
  let a = clamp(i.alpha, 0.0, 1.0);
  return vec4<f32>(vec3<f32>(c) * a, a);
}
