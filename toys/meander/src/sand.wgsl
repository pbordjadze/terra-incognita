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

fn vnoise(q: vec2<f32>) -> f32 {
  let i = floor(q);
  let f = q - i;
  let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), w.x),
             mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), w.x), w.y);
}

// grains over a pixel: the cells' counts, filtered between their centres, read a little off where the
// pixel is (the grains of a cell don't lie on its square: the edges of a heap wander as sand's do)
fn count(q: vec2<f32>) -> f32 {
  let s = q / (u.cell * 1.7);
  let off = (vec2<f32>(vnoise(s), vnoise(s + vec2<f32>(17.0, 3.0))) - 0.5) * u.cell * 1.2;
  // a smooth (cubic B-spline) read between the cells' centres, four filtered taps: a plain filtered
  // read leaves the cells' squares in a heap's slope
  let t = (q + off) / u.cell - 0.5;
  let i = floor(t);
  let f = t - i;
  let w0 = (1.0 - f) * (1.0 - f) * (1.0 - f) / 6.0;
  let w1 = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
  let w2 = (1.0 + 3.0 * f + 3.0 * f * f - 3.0 * f * f * f) / 6.0;
  let w3 = f * f * f / 6.0;
  let g0 = w0 + w1;
  let g1 = w2 + w3;
  let h0 = (i - 1.0 + w1 / g0 + 0.5) / u.grid;
  let h1 = (i + 1.0 + w3 / g1 + 0.5) / u.grid;
  let a = textureSampleLevel(grains, lin, vec2<f32>(h0.x, h0.y), 0.0).r;
  let b = textureSampleLevel(grains, lin, vec2<f32>(h1.x, h0.y), 0.0).r;
  let c = textureSampleLevel(grains, lin, vec2<f32>(h0.x, h1.y), 0.0).r;
  let d = textureSampleLevel(grains, lin, vec2<f32>(h1.x, h1.y), 0.0).r;
  return (g0.y * (g0.x * a + g1.x * b) + g1.y * (g0.x * c + g1.x * d)) * 255.0;
}

// the lamp let through the grains over a point of the glass: thin sand is single grains of more than one
// size lying where they fell (the glass between them clear), deeper sand evens out as the grains under
// the top ones fill the gaps, and the grains lie in clumps, as poured sand does
fn lamp_through(q: vec2<f32>, n: f32) -> f32 {
  let px = u.px;
  // cleared glass: the odd grain left is too few to see
  if (n < 0.8) {
    return 1.0;
  }
  // (each noise read turned to its own angle, so no lattice lines up into a grid)
  let r1 = mat2x2<f32>(0.866, 0.5, -0.5, 0.866);
  let r2 = mat2x2<f32>(0.259, 0.966, -0.966, 0.259);
  let clump = 0.6 + 0.8 * vnoise(r1 * q / (9.0 * px));
  // where grains lie: blobs of two sizes, the larger fewer
  let g = vnoise(r2 * q / (1.7 * px)) * 0.55 + vnoise(r1 * q / (4.3 * px) + vec2<f32>(7.0, 2.0)) * 0.45;
  let depth = n * clump / 6.0;
  // the share of the glass the grains cover (all of it, past two or three grains deep); a spot is
  // covered if its g is among the highest that share, and its grains pile there
  let p = clamp(depth * 0.4, 0.0, 1.0);
  let edge = mix(0.85, 0.12, p);
  let cover = smoothstep(edge - 0.14, edge + 0.14, g);
  let kk = mix(mix(cover * depth / max(p, 0.08), depth, 0.35), depth, smoothstep(2.5, 4.0, depth));
  // each grain lets through more than half the lamp (quartz, a darker mineral here and there)
  let a = 0.56 + 0.14 * vnoise(r2 * q / (2.5 * px) + vec2<f32>(3.0, 9.0));
  // and deep sand stops the light faster than its grains one by one would: what gets past the top
  // grains is scattered back and forth in the deeper ones
  return exp(log(a) * kk - max(kk - 3.0, 0.0) * 0.55);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let px = u.px;
  let q = fc.xy;
  let n = count(q);
  // the grains, seen through the camera's lens a little soft: four looks a pixel apart, averaged
  var through = 0.0;
  for (var j = 0; j < 4; j++) {
    let o = vec2<f32>(f32(j & 1) - 0.5, f32(j >> 1u) - 0.5) * 1.1 * px;
    through += lamp_through(q + o, n);
  }
  through *= 0.25;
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
  let print = smoothstep(-0.15, 1.05, pow(v, 0.85)) + (hash(floor(fc.xy / (2.0 * px)) + u.drawing) - 0.5) * 0.025;
  let tone = vec3<f32>(print) * vec3<f32>(1.0, 0.985, 0.96) + vec3<f32>(0.012);
  return vec4<f32>(tone, 1.0);
}
