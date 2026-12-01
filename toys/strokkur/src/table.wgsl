// The lit glass table and the camera over it (table.rs).
//
// fs_piece: each cut piece multiplies what light it lets through into the table's transmittance (rgb, cleared
// to 1: bare lamp), so where pieces overlap their colours multiply as stacked cellophane does; paraffin paper
// adds its milkiness to alpha (scattered light), black card lets almost nothing through.
// fs_camera: the lamp under the glass (uneven, as a real lamp is, and flickering a little frame to frame), the
// paraffin's scatter, then the colour film of 1952: soft shoulder, muted colour, grain, the gate's weave.

struct U {
  size: vec2<f32>,
  ppp: f32,
  frame: f32,
  // weave x, y (px), lamp flicker, unused
  a: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: U;

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p);
  let f = fract(p);
  let w = f * f * (3.0 - 2.0 * f);
  let a = hash(i);
  let b = hash(i + vec2<f32>(1.0, 0.0));
  let c = hash(i + vec2<f32>(0.0, 1.0));
  let d = hash(i + vec2<f32>(1.0, 1.0));
  return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
}

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) local: vec2<f32>,
  @location(2) edge: vec2<f32>,
  @location(3) t: vec3<f32>,
  @location(4) ks: vec2<f32>,
  @location(5) thick: f32,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) local: vec2<f32>,
  @location(1) edge: vec2<f32>,
  @location(2) t: vec3<f32>,
  @location(3) ks: vec2<f32>,
  @location(4) thick: f32,
};

@vertex fn vs_piece(v: VI) -> VO {
  var o: VO;
  o.pos = vec4<f32>(v.pos.x / u.size.x * 2.0 - 1.0, 1.0 - v.pos.y / u.size.y * 2.0, 0.0, 1.0);
  o.local = v.local;
  o.edge = v.edge;
  o.t = v.t;
  o.ks = v.ks;
  o.thick = v.thick;
  return o;
}

// the creases a sheet of cellophane keeps from being handled: a few straight folds across the piece, each a
// step in how much light it bends away, with a thin bright line where the fold catches the lamp
fn creases(l: vec2<f32>, seed: f32) -> f32 {
  var k = 1.0;
  for (var j = 0; j < 3; j = j + 1) {
    let s = seed * 7.13 + f32(j) * 3.7;
    let ang = hash(vec2<f32>(s, 1.3)) * 3.14159;
    let dir = vec2<f32>(cos(ang), sin(ang));
    let off = (hash(vec2<f32>(s, 9.1)) - 0.5) * 160.0 * u.ppp;
    let d = dot(l, dir) - off;
    k = k * (1.0 + 0.018 * sign(d)) * (1.0 + 0.03 * exp(-d * d / (1.2 * u.ppp * u.ppp)));
  }
  return k;
}

@fragment fn fs_piece(i: VO) -> @location(0) vec4<f32> {
  let soft = max(i.edge.y, 0.8) * u.ppp * 0.5;
  let cov = smoothstep(0.0, soft, i.edge.x);
  let kind = i.ks.x;
  var t = i.t;
  var milk = 0.0;
  let l = i.local / u.ppp;
  if (kind < 0.5) {
    // cellophane: crinkled (a fine unevenness), creased, and its cut edge a thin dark line where the cut
    // bends the light away
    let fine = 0.96 + 0.08 * vnoise(l * 0.09 + i.ks.y);
    t = t * fine * creases(i.local, i.ks.y);
    let rim = mix(0.62, 1.0, smoothstep(0.0, 1.6 * u.ppp, i.edge.x));
    t = t * rim;
  } else if (kind < 1.5) {
    // paraffin paper: its fibres, a mottled milkiness, and its edge a little denser
    let fib = vnoise(l * vec2<f32>(0.05, 0.18) + i.ks.y) * 0.6 + vnoise(l * 0.31 + i.ks.y * 3.1) * 0.4;
    t = t * (0.9 + 0.14 * fib);
    let rim = mix(0.8, 1.0, smoothstep(0.0, 2.0 * u.ppp, i.edge.x));
    t = t * rim;
    milk = (0.55 + 0.35 * fib) * cov * i.thick;
  } else {
    // black card: almost nothing through, and (its own blend) what it covers loses its milk
    t = vec3<f32>(0.035, 0.03, 0.035);
    milk = cov;
  }
  return vec4<f32>(mix(vec3<f32>(1.0), clamp(t, vec3<f32>(0.0), vec3<f32>(1.2)), cov), milk);
}

// ---- the camera

@group(0) @binding(1) var tab: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;

@vertex fn vs_full(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn lamp(uv: vec2<f32>) -> vec3<f32> {
  // a lamp under frosted glass: brightest under the middle, falling off to the corners, and not even
  // (the light's unevenness the restorers of Kujira had to decide how much of to keep)
  let d = (uv - vec2<f32>(0.5, 0.46)) * vec2<f32>(1.0, u.size.y / u.size.x * 0.55);
  let fall = 0.8 + 0.3 * exp(-dot(d, d) * 2.4);
  let blot = 0.94 + 0.1 * vnoise(uv * vec2<f32>(3.0, 6.0) + 4.0);
  return vec3<f32>(1.0, 0.955, 0.86) * fall * blot * (1.0 + u.a.z);
}

@fragment fn fs_camera(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let px = fc.xy + u.a.xy;
  let uv = px / u.size;
  let here = textureSampleLevel(tab, lin, uv, 0.0);
  // the paraffin scatters: what comes through it is the light from all round under it, mixed
  var round = vec3<f32>(0.0);
  let r = 9.0 * u.ppp;
  for (var j = 0; j < 8; j = j + 1) {
    let a = f32(j) * 0.785 + 0.4;
    round = round + textureSampleLevel(tab, lin, (px + vec2<f32>(cos(a), sin(a)) * r) / u.size, 0.0).rgb;
  }
  round = round / 8.0;
  // paraffin glows: the light it scatters comes from all round under it, so it reads as a pale, milky
  // light of its own, whiter the more sheets are stacked
  let m = 1.0 - exp(-here.a * 1.2);
  let rl = dot(round, vec3<f32>(0.3, 0.55, 0.15));
  let milky = mix(vec3<f32>(rl), vec3<f32>(1.0, 0.99, 0.97), 0.62) * 0.97;
  var c = lamp(uv) * mix(here.rgb, milky, clamp(m * 0.92, 0.0, 0.92));
  // halation: the lamp's brightest light spreads a warm glow into the emulsion round it
  let glow = max(dot(round, vec3<f32>(0.33)) - 0.72, 0.0);
  c = c + vec3<f32>(0.22, 0.1, 0.04) * glow;
  // the film: a soft shoulder, colour less than the eye's, warm in the shadows
  c = c * 1.08 / (c * 0.55 + 0.6) * 0.62 + c * 0.38;
  let g = dot(c, vec3<f32>(0.3, 0.59, 0.11));
  c = mix(vec3<f32>(g), c, 0.86);
  c = c + vec3<f32>(0.025, 0.006, -0.01) * (1.0 - g);
  // grain, fresh each frame, strongest in the middle tones
  let gr = hash(floor(fc.xy / max(u.ppp * 0.8, 1.0)) + vec2<f32>(u.frame * 3.1, u.frame * 7.7)) - 0.5;
  c = c + gr * 0.06 * (0.35 + g * (1.0 - g) * 2.6);
  // the corners darker, as the lens has them
  let v = (fc.xy / u.size - 0.5) * vec2<f32>(1.0, 1.25);
  c = c * (1.0 - 0.35 * dot(v, v));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}

// ---- the projector: the frame as shot, every display frame

@group(0) @binding(3) var shot: texture_2d<f32>;
@fragment fn fs_show(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  return textureLoad(shot, vec2<i32>(fc.xy), 0);
}
