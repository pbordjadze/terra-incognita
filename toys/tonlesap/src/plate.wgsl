// The plate, exposed and reversed and held to the light. Every grain of the screen (`grain.wgsl`) is a little
// filter over its own patch of emulsion: the light the lens brought there (the exposure, `scene.wgsl`
// blended over the seconds the shutter is open) passes the grain's dye, through the orange-yellow
// compensating filter, onto panchromatic silver bromide; the first development blackens the negative where it
// was exposed, and the reversal leaves silver where it was not; held to the light, the grain shows its dye
// as brightly as its patch of silver lets it. No colour is painted on: each grain is only bright or dark.

struct P {
  // screen px wide, high, a grain's size (px), the exposure's gain
  a: vec4<f32>,
  // the plate's number, 0, 0, 0
  b: vec4<f32>,
};
@group(0) @binding(0) var<uniform> pu: P;
@group(0) @binding(1) var light: texture_2d<f32>; // the developed silver (develop.wgsl)
@group(0) @binding(2) var grains: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5);
  return o;
}

fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7)) + pu.b.x * 3.7) * 43758.5453); }
fn n2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h2(i), h2(i + vec2(1.0, 0.0)), w.x), mix(h2(i + vec2(0.0, 1.0)), h2(i + vec2(1.0, 1.0)), w.x), w.y);
}

// What each dye lets through, as seen held to the light (orange-red, green, blue-violet): bright and
// saturated, as the Lumières' dyes were, so three grains side by side look white.
fn dye(k: f32) -> vec3<f32> {
  if (k < 0.5) { return vec3<f32>(1.0, 0.42, 0.16); }
  if (k < 1.5) { return vec3<f32>(0.28, 0.8, 0.24); }
  return vec3<f32>(0.42, 0.34, 1.0);
}

// How much of a grain's light the glass and varnish spread over its neighbours.
const SPREAD: f32 = 0.6;

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = pu.a.xy;
  let px = i.uv * size;
  let gr = textureLoad(grains, vec2<i32>(clamp(px, vec2<f32>(0.0), size - 1.0)), 0);
  let c = pu.a.z;
  // the grain's middle: the light reaching the whole grain is read there, from the silver the developing
  // left under each dye (`develop.wgsl`)
  let mid = px + (gr.xy - 0.5) * 4.0 * c;
  let uv = clamp(mid / size, vec2<f32>(0.0), vec2<f32>(1.0));
  let sv = textureSampleLevel(light, samp, uv, 0.0).rgb;

  let k = floor(gr.z * 3.0);
  let deep = 0.88 + 0.18 * fract(gr.z * 3.0);
  let mine = select(select(sv.z, sv.y, k < 1.5), sv.x, k < 0.5);
  // this grain's patch of silver, and (for the light spread sideways in the glass and varnish) the mean of
  // what the three dyes' patches would pass here
  let own = dye(k) * deep * mine;
  let spread = (dye(0.0) * sv.x + dye(1.0) * sv.y + dye(2.0) * sv.z) / 3.0;
  // held to a diascope's daylight: three grains share the light, so each must be about three times as
  // bright to look white together
  // the grain shows most in the middle tones: where the plate is clear and bright (the sky) its three
  // patches all pass nearly all their light and the eye fuses them; in the shadows the gaps swallow it
  let tone = dot(spread, vec3<f32>(0.33));
  let blend = mix(SPREAD, 0.88, smoothstep(0.2, 0.36, tone));
  var col = mix(own, spread, blend) * 2.5;
  // lampblack between the grains
  col = col * mix(mix(0.3, 0.75, smoothstep(0.2, 0.36, tone)), 1.0, gr.w);
  // the varnish, yellowed a little
  col = col * vec3<f32>(1.0, 0.97, 0.89);

  // the black paper binding tape round the glass, its edge a little uneven
  let edge = min(min(px.x, size.x - px.x), min(px.y, size.y - px.y));
  if (edge < size.x * 0.06) {
    let tape = size.x * 0.03 * (0.85 + 0.3 * n2(px / (size.x * 0.03)));
    let inner = smoothstep(tape, tape + c * 0.8, edge);
    col = mix(vec3<f32>(0.018, 0.016, 0.015) + 0.01 * n2(px * 0.3), col, inner);
    // the emulsion thins at the rim where it met the mask
    col = col * mix(0.82, 1.0, smoothstep(tape, tape + size.x * 0.02, edge));
  }

  let enc = pow(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
  return vec4<f32>(enc, 1.0);
}
