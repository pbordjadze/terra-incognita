// The sheets on the table: coloured paper with a fine fibre, brown wrapping paper with a coarse one and its
// creases, tissue streaked along its length, and thread in a running stitch. Each piece's fibre is its
// own (it moves with the piece); the lamp is one even light, a little warmer at the middle.

struct U { size: vec2<f32>, ppp: f32, light: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) sheet: vec2<f32>,
  @location(2) color: vec4<f32>,
  @location(3) look: vec2<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) sheet: vec2<f32>,
  @location(1) color: vec4<f32>,
  @location(2) @interpolate(flat) look: vec2<f32>,
  @location(3) screen: vec2<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.sheet = v.sheet;
  o.color = v.color;
  o.look = v.look;
  o.screen = v.pos;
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

// fibres: short streaks laid mostly one way
fn fibre(q: vec2<f32>, seed: f32) -> f32 {
  let a = vnoise(q * vec2<f32>(0.9, 0.12) + seed);
  let b = vnoise(q * vec2<f32>(0.15, 0.8) + seed * 1.7);
  return (a - 0.5) * 0.7 + (b - 0.5) * 0.3;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch
  let aa = max(length(fwidth(q)), 0.05);
  let kind = i32(i.look.x + 0.5);
  let seed = i.look.y;
  var c = i.color.rgb;
  var a = i.color.a;
  let mottle = vnoise(q * 0.035 + seed) - 0.5;
  if (kind == 0) {
    c = c * (1.0 + 0.05 * fibre(q, seed) + 0.04 * mottle);
  } else if (kind == 1) {
    // wrapping paper: coarse fibre, a few soft creases that catch the lamp
    let crease = 1.0 - smoothstep(0.0, 2.2, abs(fract((q.x * 0.31 + q.y * 0.83) / 210.0 + 0.5 * vnoise(q * 0.004 + seed)) - 0.5) * 210.0);
    c = c * (1.0 + 0.09 * fibre(q * 0.8, seed) + 0.07 * mottle + 0.05 * crease);
    let speck = step(0.985, h2(floor(q * 0.7) + seed));
    c = mix(c, c * 0.72, speck * 0.6);
  } else if (kind == 2) {
    // tissue: thin, the paper below showing through, streaked along its length
    let streak = vnoise(vec2<f32>(q.x * 0.08, q.y * 1.4) + seed);
    a = a * (0.55 + 0.35 * streak);
    c = c * (0.94 + 0.1 * streak);
  } else {
    // a running stitch: thread 3 points on, 2 off, along the piece
    let d = fract(q.x / 5.0);
    let on = 1.0 - smoothstep(0.6 - aa / 5.0, 0.6, d);
    a = a * on;
    c = c * (0.85 + 0.3 * vnoise(q * 1.5));
  }
  // the lamp: even, a touch warmer toward the middle, dimmer at the far corners
  let m = i.screen / u.size - 0.5;
  let lamp = (1.0 - 0.22 * dot(m, m) * 2.0) * u.light;
  c = c * lamp;
  a = clamp(a, 0.0, 1.0);
  return vec4<f32>(c * a, a);
}
