// The print: three black-and-white separation negatives, made through red, green and blue filters at three
// moments, each printed in its own light onto one colour film (separation.rs). Each strip keeps its own:
// where it sits in the gate (weave), how hard it was exposed (flicker), its grain and its dust. What stood
// still prints in its own colours; what moved between the exposures prints as the colours of the strips it
// is on, or is missing from.

struct P {
  size: vec2<f32>,
  drawing: f32,
  ppp: f32,
  // the red and green strips' weave, pixels
  weave_rg: vec4<f32>,
  // the blue strip's weave; how much grain; a dust speck's strip (0, 1, 2; -1 none)
  weave_b: vec4<f32>,
  // each strip's exposure, and the speck's place across the frame
  expose: vec4<f32>,
  dust: vec4<f32>,
};
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var red: texture_2d<f32>;
@group(0) @binding(2) var green: texture_2d<f32>;
@group(0) @binding(3) var blue: texture_2d<f32>;
@group(0) @binding(4) var lin: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let q = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(q, 0.0, 1.0);
  o.uv = vec2<f32>((q.x + 1.0) * 0.5, (1.0 - q.y) * 0.5);
  return o;
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

// The negative's grain and the print's curve: the scene's light through one filter (display values) as the
// density of the printed dye, with the toe and shoulder of a film's characteristic curve.
fn strip(v: f32, expose: f32, grain: f32) -> f32 {
  let lin = max(v, 0.0) * max(v, 0.0) * expose;
  let lg = log2(max(lin, 1e-4));
  let t = clamp((lg + 6.2) / 6.6, 0.0, 1.0);
  let s = t * t * (3.0 - 2.0 * t);
  let curve = mix(t, s, 0.65);
  let mid = curve * (1.0 - curve) * 4.0;
  return clamp(curve + grain * (0.35 + 0.65 * mid), 0.0, 1.0);
}

fn grain_at(px: vec2<f32>, salt: f32) -> f32 {
  // clumps a couple of pixels across at a phone's three pixels a point
  let cell = max(p.ppp * 0.75, 1.0);
  let c = floor(px / cell);
  let a = hash(c + vec2<f32>(salt, p.drawing * 0.37 + salt * 3.1));
  let b = hash(c * 1.31 + vec2<f32>(p.drawing * 0.53, salt));
  return (a + b - 1.0) * p.weave_b.z;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * p.size;
  let inv = 1.0 / max(p.size, vec2<f32>(1.0));
  let r = textureSampleLevel(red, lin, (px + p.weave_rg.xy) * inv, 0.0).r;
  let g = textureSampleLevel(green, lin, (px + p.weave_rg.zw) * inv, 0.0).g;
  let b = textureSampleLevel(blue, lin, (px + p.weave_b.xy) * inv, 0.0).b;
  var c = vec3<f32>(
    strip(r, p.expose.x, grain_at(px, 1.0)),
    strip(g, p.expose.y, grain_at(px, 2.0)),
    strip(b, p.expose.z, grain_at(px, 3.0)));
  // a speck of dust on one strip's print holds back that strip's light: a spot of the other two colours
  if (p.weave_b.w >= 0.0) {
    let d = length(px - p.dust.xy * p.size) / max(p.dust.z * p.ppp, 1.0);
    let spot = (1.0 - smoothstep(0.6, 1.0, d)) * 0.85;
    if (p.weave_b.w < 0.5) { c.x = c.x * (1.0 - spot); }
    else if (p.weave_b.w < 1.5) { c.y = c.y * (1.0 - spot); }
    else { c.z = c.z * (1.0 - spot); }
  }
  // the projector's light falling off at the corners
  let v = i.uv - vec2<f32>(0.5);
  let fall = 1.0 - 0.32 * dot(v, v) * 2.0;
  return vec4<f32>(c * fall, 1.0);
}
