// The camera: the plate (the page with its cuttings laid on it) shot a frame at a time onto high-contrast
// black-and-white 35 mm, and the print projected. The stock keeps black and white and little between: the
// paper's grey goes white, the pen's grey goes black, and the edge between falls where the grain decides.
// The frame weaves a little in the gate, each frame's exposure is its own, dust lands on the print.
// p0: the frame number, the exposure (0 black), pixels a point, motion (0 with Reduce Motion).
// `tex` is the plate as last laid.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let k = u.p0.z;
  let m = u.p0.w;
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(1.0, 1.4) * k * m;
  let uv = (px + weave) / u.size;
  // the lens: a little of each neighbour
  let o = 0.7 * k / u.size;
  var c = textureSampleLevel(tex, samp, uv, 0.0).r * 0.5;
  c = c + textureSampleLevel(tex, samp, uv + vec2<f32>(o.x, 0.0), 0.0).r * 0.125;
  c = c + textureSampleLevel(tex, samp, uv - vec2<f32>(o.x, 0.0), 0.0).r * 0.125;
  c = c + textureSampleLevel(tex, samp, uv + vec2<f32>(0.0, o.y), 0.0).r * 0.125;
  c = c + textureSampleLevel(tex, samp, uv - vec2<f32>(0.0, o.y), 0.0).r * 0.125;
  // the light on the stand falls off to the corners, and each frame's exposure differs
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  let lamp = 1.0 - dot(v, v) * 0.35 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.04 * m;
  // grain in the emulsion, coarse at 35 mm high contrast, new every frame
  let g = (hash2(floor(px / (1.6 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5)
        + (noise2(px / (5.0 * k) + vec2<f32>(f * 3.1, f * 1.3)) - 0.5) * 0.8;
  let e = c * lamp + g * 0.16;
  // the stock's curve: steep, nearly a switch between black and white
  var d = smoothstep(0.40, 0.62, e);
  // the print: its white not quite white, its black not quite black
  d = 0.06 + d * 0.88;
  // dust on the print: dark specks, and the odd hair
  let cell = floor(px / (70.0 * k));
  let hh = hash2(cell + vec2<f32>(f * 0.37, f * 0.11));
  if (hh > 0.985 && m > 0.5) {
    let p = (vec2<f32>(hash2(cell + f), hash2(cell - f)) + cell) * 70.0 * k;
    if (length(px - p) < (0.8 + 1.6 * hash2(cell * 1.3 + f)) * k) { d = d * 0.25; }
  }
  if (m > 0.5 && hash2(vec2<f32>(f, 11.0)) > 0.93) {
    // a scratch down the print for a frame
    let sx = hash2(vec2<f32>(f, 12.0)) * u.size.x;
    if (abs(px.x - sx) < 0.6 * k) { d = min(1.0, d + 0.4); }
  }
  let out = d * u.p0.y;
  return vec4<f32>(vec3<f32>(out), 1.0);
}
