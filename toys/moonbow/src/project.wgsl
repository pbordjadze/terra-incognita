// The projector: the current film frame thrown on the screen by an arc lamp (print.rs). The frame sits a
// little differently in the gate each time (the weave), the lamp's light breathes from frame to frame (the
// flicker) and is hottest in the middle, and the worn print carries dust and the odd scratch.

struct U { a: vec4<f32> }; // screen px wide, high, drawing, Reduce Motion
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var film: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn h1(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let f = u.a.z;
  let still = u.a.w;
  let size = u.a.xy;
  // the weave: a slow drift and a small jump each frame, mostly up and down (the sprockets)
  let drift = vec2<f32>(sin(f * 0.37) * 0.4, sin(f * 0.23 + 1.0) * 0.8);
  let jump = (vec2<f32>(h1(vec2<f32>(f, 1.0)), h1(vec2<f32>(f, 2.0))) - 0.5) * vec2<f32>(0.6, 1.6);
  let weave = (drift + jump) * size.x / 1179.0 * 2.2 * (1.0 - still);
  // the frame is a hair larger than the screen, so the weave never shows its edge
  let uv = ((fc.xy + weave) / size - 0.5) * 0.992 + 0.5;
  let c = textureSample(film, samp, uv).rgb;
  var col = pow(c, vec3<f32>(2.2));
  // the lamp: hottest in the middle, a breath of flicker each frame
  let d = (uv - 0.5) * vec2<f32>(1.0, size.y / size.x * 0.55);
  let hot = 1.06 - 0.32 * dot(d, d) * 2.0;
  let flicker = 1.0 + (h1(vec2<f32>(f, 9.0)) - 0.5) * 0.07 * (1.0 - still);
  col = col * hot * flicker;
  // dust: a speck or two a frame, a hair now and then
  for (var i = 0; i < 3; i = i + 1) {
    let fi = f32(i);
    if h1(vec2<f32>(f, fi + 20.0)) < 0.55 { continue; }
    let at = vec2<f32>(h1(vec2<f32>(f, fi + 30.0)), h1(vec2<f32>(f, fi + 40.0))) * size;
    let r = (1.0 + 2.5 * h1(vec2<f32>(f, fi + 50.0))) * size.x / 1179.0 * 1.6;
    let dd = length(fc.xy - at);
    col = col * (1.0 - 0.75 * (1.0 - smoothstep(r * 0.5, r, dd)) * (1.0 - still));
  }
  // a scratch along the film, lasting a few seconds, coming and going
  let run = floor(f / 40.0);
  if h1(vec2<f32>(run, 61.0)) < 0.45 {
    let x = h1(vec2<f32>(run, 62.0)) * size.x + sin(f * 0.9) * 3.0;
    let w = size.x / 1179.0 * 1.4;
    col = col * (1.0 - 0.28 * (1.0 - smoothstep(0.0, w, abs(fc.x - x))) * (1.0 - still));
  }
  return vec4<f32>(pow(max(col, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)), 1.0);
}
