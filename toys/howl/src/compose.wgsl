// The frame under the camera: the gouache ground seen through its coat of palm wax (warm, glossy, laid with
// a broad brush), and the figures on top in liquid wax, their thickness catching the copy stand's lamps.
// On a phone, its few words scratched through the wax to the ground (sgraffito).
struct C {
  size: vec2<f32>, wsize: vec2<f32>,
  time: f32, mode: f32, frame: f32, motion: f32,
  atlas: vec4<f32>,
  w0: vec4<f32>, i0: vec4<f32>, w1: vec4<f32>, i1: vec4<f32>, w2: vec4<f32>, i2: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u: C;
@group(0) @binding(1) var ground: texture_2d<f32>;
@group(0) @binding(2) var wax: texture_2d<f32>;
@group(0) @binding(3) var words: texture_2d<f32>;
@group(0) @binding(4) var samp: sampler;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

// The coat of wax over the whole board, laid with a broad brush: its height (strokes long and level,
// turning slowly across the board), in px of a 1080-line picture.
fn glaze(q: vec2<f32>) -> f32 {
  let a = 0.25 * (noise2(q / 420.0) - 0.5);
  let d = vec2(cos(a), sin(a));
  let s = vec2(dot(q, d), dot(q, vec2(-d.y, d.x)));
  let stroke = floor(s.y / 26.0);
  let ridge = noise2(vec2(s.x / 160.0 + stroke * 3.7, s.y / 9.0));
  return ridge * 0.7 + noise2(q / 5.0) * 0.12 + noise2(vec2(s.x / 30.0, stroke)) * 0.25;
}

// One line of words: how much of it is cut at `px` (0..1).
fn line(px: vec2<f32>, w: vec4<f32>, info: vec4<f32>) -> f32 {
  if (info.w <= 0.001 || px.x < w.x || px.y < w.y || px.x > w.x + w.z || px.y > w.y + w.w) { return 0.0; }
  let k = (px - w.xy) / w.zw;
  let row = u.atlas.z;
  let a = vec2(k.x * info.z, (info.x + k.y) * row) / u.atlas.xy;
  return textureSampleLevel(words, samp, a, 0.0).r * info.w;
}

fn cut(px: vec2<f32>) -> f32 {
  return max(line(px, u.w0, u.i0), max(line(px, u.w1, u.i1), line(px, u.w2, u.i2)));
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  // the ground seen through its coat of wax: a little diffused, as through anything translucent
  let gk = 2.4 * u.size.y / 1080.0 / u.size;
  let g = textureSampleLevel(ground, samp, i.uv, 0.0).rgb * 0.4
    + (textureSampleLevel(ground, samp, i.uv + vec2(gk.x, 0.3 * gk.y), 0.0).rgb
     + textureSampleLevel(ground, samp, i.uv - vec2(gk.x, 0.3 * gk.y), 0.0).rgb
     + textureSampleLevel(ground, samp, i.uv + vec2(-0.3 * gk.x, gk.y), 0.0).rgb
     + textureSampleLevel(ground, samp, i.uv - vec2(-0.3 * gk.x, gk.y), 0.0).rgb) * 0.15;
  let t = 1.0 / u.wsize;
  // the figures' wax still liquid under the lamps as the frame is shot: its edges stir a pixel or two, a
  // little differently each frame of the film
  let kk = u.size.y / 1080.0;
  let wq = px / (26.0 * kk) + vec2(u.frame * 0.37, 0.0);
  let wob = (vec2(noise2(wq), noise2(wq + vec2(5.1, 2.3))) - 0.5) * 2.4 * kk * u.motion / u.size;
  let wuv = i.uv + wob;
  let w = textureSampleLevel(wax, samp, wuv, 0.0);
  let a = w.a;
  let col = w.rgb / max(a, 1e-3);
  // the palm wax over the ground: a warm, slightly milky coat with its brush's ridges (long, level strokes)
  let k = u.size.y / 1080.0;
  let gz = noise2(vec2(px.x / (90.0 * k), px.y / (7.0 * k))) * 0.6 + noise2(px / (16.0 * k)) * 0.4;
  // (palm wax is a little milky and yellow: the darks lifted toward a warm umber, the lights warmed)
  var base = g * vec3(0.97, 0.92, 0.80) * (0.94 + 0.12 * gz) + vec3(0.022, 0.014, 0.008) * (0.6 + 0.8 * gz);
  // the wax's relief from its thickness: a normal from its slope
  let hx = textureSampleLevel(wax, samp, wuv + vec2(t.x, 0.0), 0.0).a - textureSampleLevel(wax, samp, wuv - vec2(t.x, 0.0), 0.0).a;
  let hy = textureSampleLevel(wax, samp, wuv + vec2(0.0, t.y), 0.0).a - textureSampleLevel(wax, samp, wuv - vec2(0.0, t.y), 0.0).a;
  let q = px / k;
  let g0 = glaze(q);
  let gx = (glaze(q + vec2(1.5, 0.0)) - g0) * 0.9;
  let gy = (glaze(q + vec2(0.0, 1.5)) - g0) * 0.9;
  let n = normalize(vec3(-hx * 2.6 - gx, -hy * 2.6 - gy, 1.0));
  // the copy stand's lamp, high to the upper left
  let l = normalize(vec3(-0.45, -0.55, 0.70));
  let diff = 0.82 + 0.3 * dot(n, l);
  let h = normalize(l + vec3(0.0, 0.0, 1.0));
  let spec = pow(max(dot(n, h), 0.0), 18.0);
  // wax is translucent: thin, the ground shows through it; thick, its own colour
  let cover = 1.0 - exp(-4.6 * a);
  var c = mix(base, col * diff, cover);
  c = c + vec3(1.0, 0.94, 0.80) * spec * (0.10 * cover + 0.03) * (0.4 + 0.6 * g0);
  // the words, scratched through to the ground's paper, their cut edges catching the light
  if (u.mode > 0.5) {
    let m = cut(px);
    let below = cut(px - vec2(1.2, 1.2) * k);
    let paper = vec3(0.88, 0.84, 0.74);
    c = mix(c, c * 0.55, clamp(below - m, 0.0, 1.0) * 0.8);
    c = mix(c, paper, m);
  }
  // the lamps' fall-off across the board, and the film's own faint flicker
  let v = length((i.uv - 0.5) * vec2(1.0, 0.8));
  c = c * (1.04 - 0.22 * v * v) * (1.0 + 0.012 * u.motion * (hash2(vec2(u.frame, 1.0)) - 0.5));
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
