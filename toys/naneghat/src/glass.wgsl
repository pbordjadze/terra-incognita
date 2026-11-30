// The stand's passes (glass.rs). One uniform shape for all: a, b, c as each pass names them.
//   veil:  a = (size px, plane, frame)  b = (paper drift px, dust, light)  c = (horizon px, wind, ppp, -)
//   blur:  a = (direction, scale of the output against the source, -)
//   film:  a = (size px, frame, flicker)  b = (weave px, ppp, still)
struct U { a: vec4<f32>, b: vec4<f32>, c: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var src: texture_2d<f32>;
@group(0) @binding(3) var blurred: texture_2d<f32>;
@group(0) @binding(4) var mask: texture_2d<f32>;

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

// A 9-tap Gaussian, one direction at a time, into the half-size target.
@fragment fn fs_blur(i: VO) -> @location(0) vec4<f32> {
  let dims = vec2<f32>(textureDimensions(src)) * u.a.z;
  let step = u.a.xy * 2.6 / dims;
  let w = array<f32, 5>(0.2270, 0.1945, 0.1216, 0.0540, 0.0162);
  var c = textureSample(src, samp, i.uv) * w[0];
  for (var k = 1; k < 5; k++) {
    let o = step * f32(k);
    c += (textureSample(src, samp, i.uv + o) + textureSample(src, samp, i.uv - o)) * w[k];
  }
  return c;
}

// The bottom glass: the sky painted on paper, lit from above. Slate cloud at the top, the bright band of
// the monsoon's under-light low down, and below it the valley full of cloud.
fn sky(px: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
  let h = u.c.x;
  let y = px.y / size.y;
  let hy = h / size.y;
  let top = vec3<f32>(0.30, 0.355, 0.37);
  let mid = vec3<f32>(0.62, 0.665, 0.655);
  let band = vec3<f32>(0.80, 0.81, 0.77);
  let low = vec3<f32>(0.70, 0.735, 0.72);
  var c = mix(top, mid, smoothstep(0.0, hy, y));
  c = mix(c, band, smoothstep(hy - 0.12, hy, y) * (1.0 - smoothstep(hy, hy + 0.10, y)));
  c = mix(c, low, smoothstep(hy + 0.03, hy + 0.2, y));
  // the brush: broad strokes across, uneven in load
  let k = u.c.z;
  let q = px / k;
  let strokes = vnoise(vec2<f32>(q.x * 0.004, q.y * 0.03)) * 0.6 + vnoise(q * 0.015) * 0.4;
  c = c * (0.9 + 0.17 * strokes);
  return c;
}

// The paper's fibres: a little lighter and darker along its grain.
fn fibres(px: vec2<f32>) -> f32 {
  let q = px / u.c.z;
  return 0.93 + 0.1 * vnoise(vec2<f32>(q.x * 0.05, q.y * 0.012)) + 0.05 * vnoise(q * 0.4);
}

@fragment fn fs_veil(i: VO) -> @location(0) vec4<f32> {
  // What is already on the frame (the planes under this one) is not read here: the blend adds it, times this
  // fragment's alpha (glass.rs `SEEN`), so the colour returned is what the paper adds and the alpha how much
  // of the frame under it shows through.
  let size = u.a.xy;
  let px = i.uv * size;
  let plane = u.a.z;
  let light = u.b.w;
  let m = textureSample(mask, samp, i.uv);
  let blur = textureSample(blurred, samp, i.uv).rgb;
  let drift = u.b.xy;
  let fib = fibres(px - drift);
  var c: vec3<f32>;
  var seen = 0.0;
  if (plane < 0.5) {
    c = sky(px, size);
  } else {
    // tracing paper: each layer passes some light from below, diffused as far as the paper is lifted
    // above what it covers, and sends back the lamps' light it catches
    let layers = m.r * 4.0;
    let lift = clamp(m.g / max(m.r, 0.004), 0.0, 1.0);
    // the spray, laid as torn tracing paper too, layer on layer where it is thicker
    // torn, not cut: the edge wanders at two scales, and the fibres show at it
    let q = (px - drift * 1.6) / u.c.z;
    let tear = (vnoise(q * 0.05) - 0.5) * 0.6 + (vnoise(q * 0.22) - 0.5) * 0.35;
    let b = m.b * 2.4 + tear;
    let spray = smoothstep(0.62, 0.68, b) + smoothstep(1.25, 1.31, b) + smoothstep(2.0, 2.06, b);
    let n = layers + spray * 0.85;
    let diffuse = clamp(lift * 1.1 + layers * 0.08 + spray * 0.3, 0.0, 1.0) * smoothstep(0.0, 0.6, n);
    let t = exp(-0.5 * n);
    // the spray's paper is a whiter, finer sheet than the clouds'
    let white = mix(vec3<f32>(0.80, 0.815, 0.80), vec3<f32>(0.97, 0.975, 0.96), clamp(spray * 0.6, 0.0, 1.0));
    let paper = white * light * fib;
    // under the paper: the frame (sharp, where the paper lies on it) and its blur (where it is lifted), so
    // the frame shows (1 - diffuse)·t, and the blur and the paper are added
    c = blur * diffuse * t + paper * (1.0 - t);
    seen = (1.0 - diffuse) * t;
  }
  // dust left on this glass: specks, softer the further the glass is from the plane in focus (2); a speck
  // darkens what is seen through it as well as the paper
  let cell = 7.0 * u.c.z;
  let g = floor(px / cell);
  let r = hash(g + plane * 13.7);
  if (r > 0.994 && plane > 0.5) {
    let centre = (g + vec2<f32>(hash(g + 1.3), hash(g + 2.9))) * cell;
    let focus = abs(plane - 2.0);
    let rad = (0.6 + 1.2 * hash(g + 4.1)) * u.c.z * (1.0 + focus * 1.5);
    let d = length(px - centre) / rad;
    let speck = exp(-d * d * 2.0) * u.b.z / (1.0 + focus);
    let k = 1.0 - 0.45 * speck;
    c = c * k + vec3<f32>(0.02) * speck;
    seen = seen * k;
  }
  return vec4<f32>(c, seen);
}

// The projector: the frame through the gate with its weave, the lamps' fall-off toward the edges, the stock's
// grain fresh each of the 24 frames a second, a little flicker, and the Soviet stock's colour.
@fragment fn fs_film(i: VO) -> @location(0) vec4<f32> {
  let size = u.a.xy;
  let px = i.uv * size;
  let k = u.b.z;
  var c = textureSample(src, samp, (px + u.b.xy) / size).rgb;
  // the lamps from above, pooled toward the middle, the corners in shade
  let q = (i.uv - vec2<f32>(0.5, 0.44)) * vec2<f32>(1.25, 0.8);
  let pool = 1.04 - 0.5 * smoothstep(0.18, 0.75, length(q));
  c = c * pool * u.a.w;
  // grain: clumps a device pixel and a half across, heaviest in the middle tones
  let gq = floor(px / max(k * 0.55, 1.0));
  let fr = select(u.a.z, 0.0, u.b.w > 0.5);
  let grain = (hash(gq + vec2<f32>(fr * 7.13, fr * 3.71)) - 0.5) + (hash(gq * 0.5 + fr) - 0.5) * 0.5;
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c + grain * 0.07 * (0.35 + lum * (1.0 - lum) * 2.6);
  // the stock: blacks lifted to a cold green-grey, the whole a little drained
  let lifted = vec3<f32>(0.04, 0.05, 0.055);
  c = lifted + c * (vec3<f32>(1.0) - lifted);
  let grey = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = mix(vec3<f32>(grey), c, 0.86);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
