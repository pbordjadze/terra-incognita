// The lamp under the glass and the camera above it (sand.rs): each pixel sees the light let through the
// grains lying over it. The glass's grains come a byte a cell (glass.rs moves them; nothing here makes
// or moves sand). Within a cell the grains lie where they fell: every grain-sized spot of the glass holds
// none, one or a few of the cell's grains, the same spot the same way until the sand there changes, so
// thin sand shows as single grains against the lamp and deep sand goes black.
struct U { size: vec2<f32>, grid: vec2<f32>, cell: f32, drawing: f32, px: f32, pad: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var grains: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

// grains over a pixel (the cells' counts, filtered between their centres)
fn count(q: vec2<f32>) -> f32 {
  return textureSampleLevel(grains, lin, q / (u.grid * u.cell), 0.0).r * 255.0;
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let px = u.px;
  let q = fc.xy;
  let n = count(q);
  // a grain is about a point and a half across: the spot of glass this pixel looks through, and how
  // many of the cell's grains came to rest on it (six grains a cell put one on each spot, on average:
  // each spot takes its next grain at its own share of the count, so grains arrive one by one)
  // (two lattices of spots, half a spot apart, each holding half the grains: no grid shows)
  let size = 2.4 * px;
  var kk = 0.0;
  for (var l = 0; l < 2; l++) {
    let o = vec2<f32>(f32(l) * 0.5, f32(l) * 0.37) * size;
    let spot = floor((q + o) / size);
    let s0 = spot + vec2<f32>(f32(l) * 113.0, 0.0);
    let h1 = hash(s0);
    let h2 = hash(s0 + vec2<f32>(31.7, 11.3));
    let h3 = hash(s0 + vec2<f32>(5.1, 77.9));
    let k = floor(n / 12.0 + h1);
    // the grain is round, not square, and lies a little off the spot's middle
    let f = fract((q + o) / size) - 0.5 - (vec2<f32>(h2, h3) - 0.5) * 0.5;
    let body = 1.0 - smoothstep(0.18, 0.6, length(f));
    kk += k * (0.3 + 1.0 * body);
  }
  // (deeper sand evens out: the grains under the top ones fill the gaps between them)
  kk = mix(kk, n / 6.0, smoothstep(1.0, 6.0, n / 6.0));
  let h2 = hash(floor(q / size) + vec2<f32>(31.7, 11.3));
  // each grain lets through about half the lamp, some more, some less (quartz, a darker mineral)
  let a = 0.46 + 0.16 * h2;
  var through = exp(log(a) * kk);
  // light scattered in the sand: a thin edge glows a little past where its grains lie
  let r = u.cell * 1.3;
  let near = (count(q + vec2<f32>(r, 0.0)) + count(q - vec2<f32>(r, 0.0))
            + count(q + vec2<f32>(0.0, r)) + count(q - vec2<f32>(0.0, r))) * 0.25;
  through = max(through, exp(-near / 5.0) * 0.45);
  // the lamp under the glass: hot in the middle of the box, falling off to its corners
  let c = (fc.xy / u.size - vec2<f32>(0.5, 0.5)) * vec2<f32>(0.8, 1.0);
  let lamp = 1.0 - 0.40 * dot(c, c);
  // black-and-white film: the print's toe and shoulder, and its own grain, new each drawing
  let v = clamp(through * lamp, 0.0, 1.0);
  let print = smoothstep(0.0, 1.0, pow(v, 0.9)) + (hash(floor(fc.xy / (1.5 * px)) + u.drawing) - 0.5) * 0.04;
  let tone = vec3<f32>(print) * vec3<f32>(1.0, 0.985, 0.96) + vec3<f32>(0.012);
  return vec4<f32>(tone, 1.0);
}
