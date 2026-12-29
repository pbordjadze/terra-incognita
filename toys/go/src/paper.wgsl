// The papers on the stand, as the camera saw them: each piece's sheet (its grey, its fibre, one sheet a
// little unlike the next) and what was drawn on it in pen and brush before it was cut: the kaya's grain,
// a turned bowl's rings, the tatami's rush, slate's dull face, the clam shell's stripes, a sleeve's kasuri.
// Everything is a grey: the film saw only grey (and orthochromatic stock saw kaya's yellow darker than
// the eye does).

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

// lines `gap` apart across y, wandering, each a little unlike the next
fn lines(q: vec2<f32>, gap: f32, w: f32, wander: f32, aa: f32, seed: f32) -> f32 {
  let y = q.y + wander * (vnoise(vec2<f32>(q.x * 0.012, q.y * 0.03) + seed) - 0.5);
  let row = floor(y / gap);
  let d = abs(fract(y / gap) - 0.5) * gap;
  let wid = w * (0.5 + h2(vec2<f32>(row, seed)));
  let broken = smoothstep(0.2, 0.45, vnoise(vec2<f32>(q.x * 0.03, row * 3.1) + seed));
  return stroke(d, wid, aa) * broken;
}

// kaya, quarter-sawn: straight fine grain, the lines bunching and parting
fn grain(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let bunch = vnoise(vec2<f32>(0.0, q.y * 0.02) + seed) * 2.0;
  return lines(q, 2.6 + bunch, 0.35, 3.0, aa, seed) * 0.6
       + lines(q + vec2<f32>(0.0, 1.3), 9.0, 0.6, 5.0, aa, seed + 4.0) * 0.4;
}

// a turned bowl seen from above: rings round its middle
fn rings(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let r = length(q) + 1.8 * vnoise(q * 0.05 + seed);
  let gap = 2.4;
  let d = abs(fract(r / gap) - 0.5) * gap;
  let on = smoothstep(0.3, 0.6, vnoise(vec2<f32>(atan2(q.y, q.x) * 3.0, floor(r / gap)) + seed));
  return stroke(d, 0.4, aa) * on;
}

// tatami: the rush in fine rows along the mat, crossed by the warp every few points
fn tatami(q: vec2<f32>, aa: f32, seed: f32) -> f32 {
  let rush = stroke(abs(fract(q.y / 1.9) - 0.5) * 1.9, 0.45, aa) * 0.55;
  let warp = stroke(abs(fract(q.x / 14.0) - 0.5) * 14.0, 0.7, aa) * 0.5;
  let knot = stroke(abs(fract((q.x + 7.0 * floor(q.y / 1.9)) / 3.5) - 0.5) * 3.5, 0.5, aa) * 0.18;
  return max(max(rush, warp), knot) * (0.7 + 0.3 * vnoise(q * 0.2 + seed));
}

// kasuri: small blurred crosses woven in the cloth
fn kasuri(q: vec2<f32>, aa: f32) -> f32 {
  let g = fract(q / 9.0) - 0.5;
  let c = min(abs(g.x), abs(g.y)) * 9.0;
  let arm = max(abs(g.x), abs(g.y)) * 9.0;
  return stroke(c, 1.2, aa + 0.4) * (1.0 - smoothstep(2.0, 3.0, arm));
}

fn hatch(q: vec2<f32>, aa: f32) -> f32 {
  return stroke(abs(fract((q.x + q.y) / 3.0) - 0.5) * 3.0, 0.45, aa);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.sheet / u.ppp;
  // derivatives first, outside any branch (Chrome's compiler refuses them in one)
  let aa = max(length(fwidth(q)), 0.05);
  let seed = i.look.w;
  let kind = i32(i.look.y + 0.5);
  // a round piece's own unit disc (stones), from its size
  let rn = i.sheet / max(i.alpha.y * 0.5, 1.0);
  var tone = i.look.x + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.03;
  tone += (vnoise(q * 0.07 + seed) - 0.5) * 0.03 + (vnoise(q * 1.1 + seed * 3.0) - 0.5) * 0.02;
  var ink = 0.0;
  var light = 0.0;
  var alpha = clamp(i.alpha.x, 0.0, 1.0);
  if (kind == 1) { ink = grain(q, aa, seed); }
  else if (kind == 2) { ink = rings(q, aa, seed); }
  else if (kind == 3) { ink = tatami(q, aa, seed); }
  else if (kind == 4) {
    // slate: dull, the brush's crescent of light on the side toward the lamps
    let c = length(rn - vec2<f32>(-0.18, -0.2));
    let crescent = smoothstep(0.82, 0.62, c) * smoothstep(0.42, 0.62, c);
    light = crescent * 0.22 * smoothstep(0.1, -0.5, rn.x + rn.y);
    tone += (vnoise(q * 0.6 + seed) - 0.5) * 0.04;
  } else if (kind == 5) {
    // shell: the clam's fine stripes across, a shade toward the rim
    let y = q.y + 1.5 * sin(q.x * 0.15 + seed);
    ink = stroke(abs(fract(y / 1.6) - 0.5) * 1.6, 0.35, aa) * 0.16 * smoothstep(0.95, 0.3, length(rn));
    tone -= 0.1 * smoothstep(0.55, 1.0, length(rn));
    light = 0.06 * smoothstep(0.5, 0.0, length(rn - vec2<f32>(-0.3, -0.3)));
  } else if (kind == 6) { ink = hatch(q, aa); }
  else if (kind == 7) { ink = kasuri(q, aa); }
  else if (kind == 9) {
    // a wash: thinner toward its edge
    alpha = alpha * smoothstep(1.0, 0.2, length(rn)) * (0.6 + 0.4 * vnoise(q * 0.15 + seed));
  }
  var c = mix(tone, 0.07, clamp(ink * i.look.z, 0.0, 1.0));
  c = min(c + light, 0.96);
  return vec4<f32>(vec3<f32>(c) * alpha, alpha);
}
