// The print (plate.rs): a frame's exposure as the film keeps it. Light that piles up rolls off toward white
// as an emulsion's does (1 - e^-x), a little of the brightest spreads into the emulsion around it
// (halation), the black is the film's own, never quite black, and the grain is new on every frame. The frame
// weaves a fraction of a pixel in the gate and the lamp breathes a percent from one exposure to the next.

struct U { screen: vec4<f32> };
@group(0) @binding(0) var plate: texture_2d<f32>;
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
  let n = u.screen.w;
  // the gate's weave: the whole frame a fraction of a pixel off, new each frame
  let weave = (vec2<f32>(hash(vec2<f32>(n, 1.3)), hash(vec2<f32>(n, 7.1))) - vec2<f32>(0.5)) * 0.6 * u.screen.z / size;
  let uv = i.uv + weave;
  let x = textureSample(plate, smp, uv).rgb;
  // halation: the brightest light spreading a little in the emulsion
  let d = vec2<f32>(5.0 * u.screen.z) / size;
  var b = vec3<f32>(0.0);
  b += textureSample(plate, smp, uv + vec2<f32>(d.x, 0.0)).rgb;
  b += textureSample(plate, smp, uv - vec2<f32>(d.x, 0.0)).rgb;
  b += textureSample(plate, smp, uv + vec2<f32>(0.0, d.y)).rgb;
  b += textureSample(plate, smp, uv - vec2<f32>(0.0, d.y)).rgb;
  let halo = max(b * 0.25 - vec3<f32>(0.6), vec3<f32>(0.0)) * vec3<f32>(0.55, 0.35, 0.25);
  // the lamp's breath from one exposure to the next
  let lamp = 1.0 + (hash(vec2<f32>(n, 3.7)) - 0.5) * 0.03;
  let light = (x + halo) * lamp;
  var col = vec3<f32>(1.0) - exp(-light * 1.25);
  let hot = max(max(light.r, light.g), light.b);
  col = mix(col, vec3<f32>(1.0, 0.98, 0.94), clamp((hot - 1.6) * 0.2, 0.0, 0.5));
  // the film's black, a little lifted toward the middle of the frame where the lens is brightest
  let q = (i.uv - vec2<f32>(0.5, 0.52)) * vec2<f32>(size.x / size.y, 1.0);
  let base = vec3<f32>(0.020, 0.017, 0.014) * (1.1 - 1.2 * dot(q, q));
  // grain, coarser in the shadows, a fresh draw each frame
  let g = hash(floor(i.pos.xy / max(u.screen.z * 0.8, 1.0)) + vec2<f32>(n * 17.0, n * 3.0)) - 0.5;
  let grain = g * (0.018 + 0.03 * (1.0 - col.g)) * (0.4 + col.g);
  let vign = 1.0 - 0.35 * dot(q, q);
  return vec4<f32>(max(base + col * vign + vec3<f32>(grain * 0.5), vec3<f32>(0.0)), 1.0);
}
