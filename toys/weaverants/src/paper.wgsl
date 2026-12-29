// The stand as the camera sees it: the blackboard (a slate's near-black, smeared where it was wiped, the
// ghosts of old chalk), the white card of the cut-outs with its fibre, the veins inked on a leaf before it
// was cut, the shadow a piece throws, and chalk: a stick dragged over the board's grain, so a line is
// broken where the stick skipped and thicker where it was pressed. Everything is a grey: the camera's
// negative saw only grey (the colour comes later, by hand, on the print).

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

fn line(d: f32, w: f32, aa: f32) -> f32 { return 1.0 - smoothstep(w * 0.5, w * 0.5 + aa, d); }

// the board: slate, wiped in long sweeps of the duster, old chalk never quite gone
fn board(q: vec2<f32>, seed: f32) -> f32 {
  var g = 0.11 + (vnoise(q * 0.004 + seed) - 0.5) * 0.04;
  // the duster's sweeps: long arcs of chalk dust never quite wiped off
  let sweep = vnoise(vec2<f32>(q.x * 0.003 + 0.4 * sin(q.y * 0.004), q.y * 0.012) + seed * 3.0);
  g += smoothstep(0.5, 0.95, sweep) * 0.07;
  g += (vnoise(q * 0.05 + seed) - 0.5) * 0.02;
  // dust of chalk caught in the slate's grain
  g += step(0.985, h2(floor(q * 0.9))) * 0.05 * vnoise(q * 0.01 + 7.0);
  return g;
}

// a leaf's veins, inked about its midrib: x along it from the stalk, y across; `len` the leaf's length
fn veins(s: vec2<f32>, len: f32, aa: f32) -> f32 {
  let x = s.x / len;
  let y = s.y / len;
  let mid = line(abs(s.y), max(1.6, 0.007 * len) * (1.15 - 0.6 * x), aa) * step(0.0, x);
  // the secondaries leave the midrib at a slant and bow toward the tip, fading before the edge
  let ay = abs(y);
  let sp = 0.12;
  let k = (x - ay * 0.95 + ay * ay * 0.9) / sp;
  let d = abs(fract(k) - 0.5) * sp * len;
  let fade = smoothstep(0.34, 0.12, ay) * smoothstep(0.02, 0.1, x) * smoothstep(1.02, 0.85, x);
  let sec = line(d, max(1.0, 0.0018 * len), aa) * fade;
  return max(mid * 0.8, sec * 0.5);
}

// a stroke of chalk: `a` along (px), `side` across (-1..1), `w` its width
fn chalk(a: f32, side: f32, w: f32, seed: f32, fine: bool) -> f32 {
  let p = u.ppp;
  // the stick's pressure wanders along the stroke
  let press = 0.7 + 0.3 * vnoise(vec2<f32>(a / (40.0 * p), seed));
  // the edge is ragged: the stick's corner and the board's grain
  let edge = 1.0 - smoothstep(0.55 * press, 1.0, abs(side) + (vnoise(vec2<f32>(a / (2.5 * p), seed + 3.0)) - 0.5) * 0.5);
  // the grain skips: where the slate's tooth is low the chalk never touched
  let gq = vec2<f32>(a / (1.3 * p), side * w / (1.3 * p));
  var tooth = vnoise(gq + seed * 11.0) * 0.6 + h2(floor(gq) + seed) * 0.4;
  var keep = 0.42;
  if (fine) { keep = 0.25; }
  let grain = smoothstep(keep, keep + 0.25, tooth + press * 0.25);
  return edge * grain * press;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let kind = i32(i.look.y + 0.5);
  let seed = i.look.w;
  let aa = max(length(fwidth(i.sheet)), 0.05);
  var c = 0.0;
  var a = clamp(i.alpha.x, 0.0, 1.0);
  if (kind == 2) {
    c = board(i.sheet / u.ppp, seed);
  } else if (kind == 4) {
    c = 0.0;
  } else if (kind == 3 || kind == 5) {
    let k = chalk(i.sheet.x, i.sheet.y, i.look.z, seed, kind == 5);
    c = 0.86 + 0.06 * h2(vec2<f32>(seed, 2.0));
    a = a * k;
  } else if (kind == 6) {
    // a pen's line: solid, its edge soft over a pixel
    c = 0.08;
    a = a * (1.0 - smoothstep(0.6, 1.0, abs(i.sheet.y)));
  } else {
    let q = i.sheet / u.ppp;
    var tone = i.look.x + (h2(vec2<f32>(seed, 1.7)) - 0.5) * 0.03;
    tone += (vnoise(q * 0.05 + seed) - 0.5) * 0.04 + (vnoise(q * 0.8 + seed * 3.0) - 0.5) * 0.03;
    var ink = 0.0;
    if (kind == 1) { ink = veins(i.sheet, max(i.look.z, 1.0), aa * 1.2); }
    c = mix(tone, 0.16, clamp(ink, 0.0, 1.0) * 0.8);
  }
  return vec4<f32>(vec3<f32>(c) * a, a);
}
