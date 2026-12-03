// The tube's face (beam.rs): the phosphor's light as the eye takes it. The glass is dark violet where nothing
// glows (TV Glow's purple-black), a line's light saturates toward white where the beam burns hardest, and the
// face throws a little of every line's light around it (the glow the halo shapes start, widened here by a
// few taps so the brightest joints bloom).

struct U { screen: vec4<f32> };
@group(0) @binding(0) var phos: texture_2d<f32>;
@group(0) @binding(1) var smp: sampler;
@group(0) @binding(2) var<uniform> u: U;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };

@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453); }

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = u.screen.xy;
  let x = textureSample(phos, smp, i.uv).rgb;
  // a few taps a little way off: the brightest light spreading in the glass
  let d = vec2<f32>(3.0 * u.screen.z) / size;
  var b = vec3<f32>(0.0);
  b += textureSample(phos, smp, i.uv + vec2<f32>(d.x, 0.0)).rgb;
  b += textureSample(phos, smp, i.uv - vec2<f32>(d.x, 0.0)).rgb;
  b += textureSample(phos, smp, i.uv + vec2<f32>(0.0, d.y)).rgb;
  b += textureSample(phos, smp, i.uv - vec2<f32>(0.0, d.y)).rgb;
  let bloom = max(b * 0.25 - vec3<f32>(0.6), vec3<f32>(0.0)) * 0.35;
  let light = x + bloom;
  // the eye's response: lines saturate, and the hottest go white
  var col = vec3<f32>(1.0) - exp(-light * 1.35);
  let hot = max(max(light.r, light.g), light.b);
  col = mix(col, vec3<f32>(1.0), clamp((hot - 1.3) * 0.25, 0.0, 0.6));
  // the dark glass: purple-black, a little lighter toward the middle, and a little grain
  let q = (i.uv - vec2<f32>(0.5, 0.42)) * vec2<f32>(size.x / size.y, 1.0);
  let glass = vec3<f32>(0.050, 0.024, 0.080) * (1.08 - 0.9 * dot(q, q));
  let grain = (hash(i.pos.xy + vec2<f32>(fract(u.screen.w * 7.0) * 91.0, 0.0)) - 0.5) * 0.008;
  return vec4<f32>(max(glass + vec3<f32>(grain), vec3<f32>(0.0)) + col, 1.0);
}
