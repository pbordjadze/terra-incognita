// What every pass shares: the camera, the clock, the ball, and the drawing's own means: a pen's ink on
// white paper, hatched lines for tone, and each person's way of filling an orca's black.
struct U {
  size: vec2<f32>, k: f32, yc: f32,
  cx: f32, cy: f32, t: f32, tilt: f32,
  // the ball: tightness, boil, its centre's depth, its radius
  ball: vec4<f32>,
  // reduce motion, the drawing's number (a new one every frame), the slap's jolt, scene pixels a point
  misc: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

const NEAR: f32 = -10.0;
const LENS: f32 = 90.0;
const PAPER: vec3<f32> = vec3<f32>(0.94, 0.93, 0.9);
const INK: vec3<f32> = vec3<f32>(0.05, 0.05, 0.06);

fn hash21(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash21(i), hash21(i + vec2(1.0, 0.0)), w.x), mix(hash21(i + vec2(0.0, 1.0)), hash21(i + vec2(1.0, 1.0)), w.x), w.y);
}
fn fbm(p0: vec2<f32>) -> f32 {
  var p = p0; var a = 0.5; var s = 0.0;
  for (var i = 0; i < 4; i++) { s += a * vnoise(p); p = p * 2.03 + vec2(7.1, 3.3); a *= 0.5; }
  return s;
}

// view (across, up, into) to world height
fn world_y(v: vec3<f32>) -> f32 { return v.y * cos(u.tilt) - v.z * sin(u.tilt); }
fn world_z(v: vec3<f32>) -> f32 { return v.y * sin(u.tilt) + v.z * cos(u.tilt); }

// Scene pixels a point: the pen's width is set in points, so a line is as fine on every screen.
fn pt() -> f32 { return max(u.misc.w, 0.5); }

// The drawing's number: a new drawing for every frame, so every line drawn on a figure wanders a little
// from the last one (the background is one drawing, shot again and again: it holds still).
fn sheet() -> f32 { return u.misc.x * 0.0 + u.misc.y * (1.0 - u.misc.x); }

// Pen hatching for a tone (0 paper .. 1 ink): parallel ruled lines at `ang`, `gap` pixels apart, thicker
// where darker, each line wavering as a hand rules it; `seed` is the drawing it belongs to.
fn hatch(px: vec2<f32>, ang: f32, gap: f32, tone: f32, seed: f32) -> f32 {
  if (tone <= 0.02) { return 0.0; }
  let d = vec2<f32>(cos(ang), sin(ang));
  let along = dot(px, d);
  let across = dot(px, vec2<f32>(-d.y, d.x));
  let row = floor(across / gap);
  let wob = (vnoise(vec2<f32>(along * 0.04, row * 1.7 + seed * 3.1)) - 0.5) * gap * 0.45;
  let f = abs(fract((across + wob) / gap) - 0.5) * gap;
  // a ruled line is narrow and dark; for a darker tone it is drawn heavier
  let w = gap * clamp(tone, 0.0, 1.0) * 0.55 + 0.25 * pt();
  // the pen lifts now and then
  let lift = step(0.12, vnoise(vec2<f32>(along * 0.012 + row * 9.3, seed)));
  return (1.0 - smoothstep(w * 0.5 - 0.5, w * 0.5 + 0.5, f)) * lift;
}

// Hatching ruled `wide` times further apart (a whole doubling), keeping only lines the closer ruling has,
// so where a figure's strokes crowd and the pen leaves some out, the ones it keeps run on unbroken.
fn hatch_wide(px: vec2<f32>, ang: f32, gap: f32, wide: f32, tone: f32, seed: f32) -> f32 {
  let nrm = vec2<f32>(-sin(ang), cos(ang));
  return hatch(px + nrm * 0.5 * gap * (wide - 1.0), ang, gap * wide, tone, seed);
}

// Two hatchings crossed, for the darker tones.
fn tone_hatch(px: vec2<f32>, tone: f32, gap: f32, seed: f32) -> f32 {
  let a = hatch(px, 0.0, gap, min(tone * 1.6, 1.0), seed);
  let b = hatch(px, 0.8, gap * 1.1, max(tone - 0.45, 0.0) * 1.8, seed + 5.0);
  return max(a, b);
}

// How each person's orca has its black filled (the same on every phone, by seat), and the pod's own:
// 0 solid ink, 1 cross-hatched, 2 stippled, 3 ruled on the slant, 4 (the pod) ruled lengthwise, open.
// `wide` rules the lines that much further apart (where a figure's strokes crowd together).
fn fill(kind: f32, px: vec2<f32>, seed: f32, wide: f32) -> f32 {
  let g = 3.6 * pt();
  if (kind < 0.5) {
    // brushed solid, the dry brush leaving a hair of paper now and then
    let streak = vnoise(vec2<f32>(px.x * 0.05, px.y * 0.6) + seed);
    return 1.0 - step(0.9, streak);
  }
  if (kind < 1.5) {
    let a = hatch_wide(px, 0.78, g, wide, 0.9, seed);
    let b = hatch_wide(px, -0.78, g, wide, 0.9, seed + 2.0);
    return max(a, b);
  }
  if (kind < 2.5) {
    // stipple: dots of the pen's point, close set
    let cs = g * 0.75 * sqrt(wide);
    let c = floor(px / cs);
    let o = vec2<f32>(hash21(c + seed), hash21(c * 1.3 + seed + 4.0)) - 0.5;
    let q = (fract(px / cs) - 0.5 - o * 0.3) * cs;
    let rad = g * 0.75 * (0.3 + 0.1 * hash21(c + 7.0));
    return 1.0 - smoothstep(rad - 0.5, rad + 0.5, length(q));
  }
  if (kind < 3.5) {
    return hatch_wide(px, 1.0, g * 0.8, wide, 1.0, seed);
  }
  // the pod's own: ruled along the body, finer and more open
  return hatch_wide(px, 0.0, g * 0.9, wide, 0.75, seed);
}


fn inked(c: f32) -> vec3<f32> { return mix(PAPER, INK, clamp(c, 0.0, 1.0)); }

fn depth01(d: f32) -> f32 { return clamp((d + 100.0) / 260.0, 0.0, 1.0); }
