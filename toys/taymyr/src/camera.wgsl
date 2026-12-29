// The camera and the print: board and cel photographed a frame at a time onto black-and-white negative
// (orthochromatic, as 1928's was), printed and projected. p0: the frame (24 a second), the drawing,
// pixels a point, motion (0 with Reduce Motion). `tex` is the stack as last composed.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let d = u.p0.y;
  let k = u.p0.z;
  let m = u.p0.w;
  // the print's weave in the gate: each frame a little off the last
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(1.0, 1.6) * k * m;
  let uv = (px + weave) / u.size;
  // the lens and the print soften the ink a little: four taps
  let o = 0.45 * k / u.size;
  var c = 0.25 * (textureSampleLevel(tex, samp, uv + vec2<f32>(o.x, 0.0), 0.0).r
    + textureSampleLevel(tex, samp, uv - vec2<f32>(o.x, 0.0), 0.0).r
    + textureSampleLevel(tex, samp, uv + vec2<f32>(0.0, o.y), 0.0).r
    + textureSampleLevel(tex, samp, uv - vec2<f32>(0.0, o.y), 0.0).r);
  // the print's density: white never quite paper, black never quite empty; a light that breathes
  let flicker = 1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.07 * m;
  var lum = mix(0.035, 0.9, c) * flicker;
  // uneven development: a slow, broad unevenness across the frame
  lum = lum * (1.0 + (noise2(px / (260.0 * k) + vec2<f32>(d * 0.013, 0.0)) - 0.5) * 0.07);
  // dust on this frame only: specks, now and then a hair, white on the print where they shaded the negative
  let cell = floor(px / (90.0 * k));
  let hd = hash2(cell + vec2<f32>(f * 0.71, f * 0.29));
  if (hd > 0.988 && m > 0.5) {
    let q = (vec2<f32>(hash2(cell + f), hash2(cell - f)) + cell) * 90.0 * k;
    let r = (0.7 + 1.8 * hash2(cell * 1.7 + f)) * k;
    let s = length(px - q);
    if (s < r) { lum = mix(lum, select(0.92, 0.02, hash2(cell + 9.0 + f) > 0.5), 0.8); }
  }
  if (hd < 0.0009 && m > 0.5) {
    let q = (vec2<f32>(hash2(cell + 3.0 + f), hash2(cell + 5.0 - f)) + cell) * 90.0 * k;
    let e = px - q;
    let bend = e.y - sin(e.x / (11.0 * k)) * 7.0 * k;
    if (abs(bend) < 0.6 * k && abs(e.x) < 34.0 * k) { lum = mix(lum, 0.9, 0.7); }
  }
  // the grain of the stock
  let g = hash2(floor(px / (1.5 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  lum = lum + g * 0.05 * (0.3 + lum);
  // the projector's light falling off to the corners
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  lum = lum * (1.0 - dot(v, v) * 0.5);
  // the silver's tone: a cold black, a white a little warm
  let col = mix(vec3<f32>(0.02, 0.022, 0.028), vec3<f32>(0.95, 0.93, 0.87), clamp(lum, 0.0, 1.05));
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
