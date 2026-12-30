// The negative developed and printed. `neg` holds the light every pass laid on this frame (rgb, linear,
// 1 = a full exposure). What comes from the process, not a filter:
//   the gate: the frame sits a little differently in the projector's gate each frame (u.weave)
//   the lamp: the camera's lamp and shutter give each frame a hair more or less light (u.flicker)
//   the stock: each dye layer's toe and shoulder, so piled-up exposures roll into a glow, and the shadows
//     keep a little colour; the print's black is the print stock's, never pure
//   the grain: dye clouds, new in every frame, each layer its own, strongest in the middle tones
//   dust: on the negative, it holds back the printing light and prints as a pale speck, a frame at a time

struct Print {
  size: vec2<f32>,
  frame: f32,
  seed: f32,
  weave: vec2<f32>,
  flicker: f32,
  ppp: f32,
  still: f32,
  pad0: f32,
  pad1: f32,
  pad2: f32,
};
@group(0) @binding(0) var<uniform> u: Print;
@group(0) @binding(1) var neg: texture_2d<f32>;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

// a dye layer's curve: exposure to the print's brightness (toe, straight line, shoulder)
fn stock(e: f32, k: f32) -> f32 {
  let x = max(e, 0.0);
  let d = 1.0 - exp(-k * x);
  return d * d * (3.0 - 2.0 * d) * 0.35 + d * 0.65;
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let px = fc.xy;
  let dims = vec2<i32>(u.size);
  let at = clamp(vec2<i32>(floor(px + u.weave)), vec2<i32>(0, 0), dims - vec2<i32>(1, 1));
  var e = textureLoad(neg, at, 0).rgb * u.flicker;
  // the three dye layers, each with its own speed
  var c = vec3<f32>(stock(e.r, 1.35), stock(e.g, 1.45), stock(e.b, 1.55));
  // the print's black and the slight crossing of the dyes in the shadows
  let black = vec3<f32>(0.022, 0.02, 0.035);
  c = black + c * (vec3<f32>(1.0, 1.0, 1.0) - black);
  // grain: a dye cloud a little over a point across, new each frame, each layer its own
  let s = vec2<f32>(u.frame * 7.13 + u.seed, u.frame * 3.31);
  let gp = floor(px / max(u.ppp * 1.1, 1.0));
  let live = 1.0 - 0.7 * u.still;
  let mid = c * (vec3<f32>(1.0, 1.0, 1.0) - c) * 4.0;
  let g = vec3<f32>(hash(gp + s), hash(gp + s + vec2<f32>(19.1, 0.0)), hash(gp + s + vec2<f32>(0.0, 23.7))) - 0.5;
  c = c + g * (0.045 * mid + 0.01) * live;
  // dust on the negative: now and then a pale speck somewhere, for one frame
  let cell = floor(px / (60.0 * u.ppp));
  let h = hash(cell + vec2<f32>(u.frame * 0.71, u.seed));
  if (h > 0.992 && u.still < 0.5) {
    let ctr = (cell + vec2<f32>(hash(cell + s), hash(cell + s + 1.0))) * 60.0 * u.ppp;
    let rr = (0.6 + 1.4 * hash(cell + s + 2.0)) * u.ppp;
    let k = smoothstep(rr, rr * 0.3, length(px - ctr));
    c = mix(c, vec3<f32>(0.85, 0.83, 0.8), k * 0.6);
  }
  // the projector's lamp is a little brighter in the middle
  let uv = px / u.size - 0.5;
  c = c * (1.0 - 0.28 * dot(uv * vec2<f32>(1.0, 0.8), uv * vec2<f32>(1.0, 0.8)));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
