// The camera over the tank: the white paper with the lamp's light on it, the shells sitting in the water,
// photographed on black-and-white 16 mm reversal and printed, as the PSSC films were: the grain of each
// frame its own, the picture weaving a little in the gate, the lamp's light flickering with the shutter.

struct S {
  size: vec2<f32>,
  ppp: f32,
  frame: f32,
  weave: vec2<f32>,
  flicker: f32,
  still: f32,
  count: f32,
  t: f32,
  // the lamp's size: how soft each edge of light is (px)
  soft: f32,
  pad: f32,
  // each shell: its middle (px), its turn, half its length (px); and how long since it was set down (s)
  shells: array<vec4<f32>, 6>,
  ages: array<vec4<f32>, 6>,
};

@group(0) @binding(0) var<uniform> s: S;
@group(0) @binding(1) var light: texture_2d<f32>;
@group(0) @binding(2) var light_s: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn hash(p: vec2<f32>) -> f32 {
  var q = fract(p * vec2<f32>(0.1031, 0.1030));
  q += dot(q, q.yx + 33.33);
  return fract((q.x + q.y) * q.x);
}

// grain: clumps of silver about a pixel and a half of the phone's points across, new each frame
fn grain(px: vec2<f32>, f: f32) -> f32 {
  let g = px / (1.3 * s.ppp) + vec2<f32>(f * 17.13, f * 5.71);
  let i = floor(g);
  let u = fract(g);
  let a = hash(i);
  let b = hash(i + vec2(1.0, 0.0));
  let c = hash(i + vec2(0.0, 1.0));
  let d = hash(i + vec2(1.0, 1.0));
  let w = u * u * (3.0 - 2.0 * u);
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y) - 0.5;
}

// the shell's own frame: along its length and across, in its half-lengths
fn local(px: vec2<f32>, sh: vec4<f32>, grow: f32) -> vec2<f32> {
  let d = px - sh.xy;
  let c = cos(sh.z);
  let n = sin(sh.z);
  return vec2<f32>(d.x * c + d.y * n, -d.x * n + d.y * c) / (sh.w * grow);
}

// a cowrie seen from above: a glossy dome, a little broader at the back, dark-mottled; and the meniscus
// at the waterline. Returns the shell's grey and how much of the pixel it covers.
fn cowrie(px: vec2<f32>, sh: vec4<f32>, age: f32) -> vec2<f32> {
  // set down: it drops the last bit into place
  let k = clamp(age / 0.22, 0.0, 1.0);
  let grow = 1.0 + 0.16 * (1.0 - k) * (1.0 - k);
  let q = local(px, sh, grow * 1.06);
  let bulge = 1.0 + 0.08 * q.x;
  let e = length(vec2<f32>(q.x, q.y / (0.64 * bulge)));
  let edge = 1.5 / (sh.w * grow);
  let cover = 1.0 - smoothstep(1.0 - edge, 1.0 + edge, e);
  // the dome's height and its tilt toward the lamp (over the middle of the paper)
  let z = sqrt(max(1.0 - e * e, 0.0));
  let to_lamp = normalize(s.size * 0.5 - sh.xy + vec2<f32>(0.0, -0.4 * s.size.y));
  let lit = dot(normalize(vec2<f32>(q.x, q.y / 0.64) + vec2<f32>(1e-4, 0.0)), to_lamp) * (1.0 - z);
  // a pale, glossy back under the lamp, darker as it curves down to the water
  // (each shell its own: some paler, some a little more honey-dark, as cowries are)
  let tone = 0.86 + 0.14 * hash(vec2<f32>(sh.z * 3.1, 1.7));
  var g = (0.30 + 0.50 * z) * tone + 0.08 * lit;
  // its mottle: soft darker spots scattered over the back
  let cell = floor(q * 4.5 + vec2<f32>(sh.z * 7.0, sh.w * 0.37));
  let f = fract(q * 4.5 + vec2<f32>(sh.z * 7.0, sh.w * 0.37)) - vec2<f32>(0.5);
  let spot = hash(cell);
  let jit = vec2<f32>(hash(cell + 3.1), hash(cell + 7.7)) - vec2<f32>(0.5);
  let sd = length(f - jit * 0.5);
  g -= 0.16 * step(0.45, spot) * (1.0 - smoothstep(0.12, 0.3, sd)) * z;
  // the gloss: the lamp's small bright reflection, off the middle toward the lamp
  let hl = q - vec2<f32>(0.0, 0.0) - to_lamp * vec2<f32>(0.28, 0.18);
  g += 0.75 * exp(-dot(hl, hl) * 60.0);
  g += 0.18 * exp(-dot(hl, hl) * 6.0);
  return vec2<f32>(g, cover);
}

@fragment fn fs_main(v: VO) -> @location(0) vec4<f32> {
  let px = v.uv * s.size + s.weave;
  let uv = px / s.size;
  // (the lamp is a small bulb, not a point: each edge of light a pixel or two soft, as on the paper; a
  // binomial three by three over the paper's own pixels, so no edge shows the pixels' steps)
  let o = s.soft / s.size;
  var e = 0.0;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let wgt = f32(2 - abs(i)) * f32(2 - abs(j)) / 16.0;
      e += wgt * textureSampleLevel(light, light_s, uv + vec2<f32>(f32(i), f32(j)) * o, 0.0).x;
    }
  }
  // the paper: dark where the light falls evenly (a projected tank's field), the crests' gathered light
  // standing out bright and thin, never quite black or white on the print
  var g = 0.05 + 0.88 * (1.0 - exp(-0.32 * e * e));
  // the shells, in the water over the paper: their shadow just beyond them, away from the lamp, then the
  // shell; and the bright line of the meniscus round each
  for (var i = 0u; i < 6u; i++) {
    if (f32(i) >= s.count) { break; }
    let sh = s.shells[i];
    let age = s.ages[i].x;
    let away = normalize(sh.xy - s.size * vec2<f32>(0.5, 0.1) + vec2<f32>(0.001, 0.001));
    let sq = local(px - away * sh.w * 0.16, sh, 1.12);
    let se = length(vec2<f32>(sq.x, sq.y / 0.64));
    g *= 1.0 - 0.45 * (1.0 - smoothstep(0.85, 1.25, se));
    let mq = local(px, sh, 1.06);
    let me = length(vec2<f32>(mq.x, mq.y / 0.64));
    let mr = (me - 1.12) * sh.w * 0.3;
    g += 0.12 * exp(-mr * mr);
    let c = cowrie(px, sh, age);
    g = mix(g, c.x, c.y);
  }
  // the print: the shutter's flicker, and the grain
  g *= s.flicker;
  g += grain(px, s.frame) * 0.07 * (1.0 - s.still * 0.5);
  // a 1960 reversal print: neutral, the faintest warmth in the lights
  let col = vec3<f32>(g * 1.005, g, g * 0.985);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
