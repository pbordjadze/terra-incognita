// The camera: the stack of board and cel shot a frame at a time on 16 mm through an old combat camera made
// over for animation, and the print projected. Grain coarse for the gauge, the frame weaving a little in the
// gate, the exposure flickering, the light falling off to the corners, dust on the print.
// p0: the frame (24 a second), the exposure (0 black: the cut between nights), pixels a point, motion (0 with
// Reduce Motion).
// `tex` is the stack as last composed.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let k = u.p0.z;
  let m = u.p0.w;
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(1.1, 1.6) * k * m;
  let uv = (px + weave) / u.size;
  // the lens is soft: a little of each neighbour
  let o = 0.8 * k / u.size;
  var c = textureSampleLevel(tex, samp, uv, 0.0).rgb * 0.6;
  c = c + textureSampleLevel(tex, samp, uv + vec2<f32>(o.x, 0.0), 0.0).rgb * 0.1;
  c = c + textureSampleLevel(tex, samp, uv - vec2<f32>(o.x, 0.0), 0.0).rgb * 0.1;
  c = c + textureSampleLevel(tex, samp, uv + vec2<f32>(0.0, o.y), 0.0).rgb * 0.1;
  c = c + textureSampleLevel(tex, samp, uv - vec2<f32>(0.0, o.y), 0.0).rgb * 0.1;
  c = c * (1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.05 * m);
  // dust on the print, white specks on the dark (a negative's dirt printed through)
  let cell = floor(px / (60.0 * k));
  let hh = hash2(cell + vec2<f32>(f * 0.37, f * 0.11));
  if (hh > 0.992 && m > 0.5) {
    let p = (vec2<f32>(hash2(cell + f), hash2(cell - f)) + cell) * 60.0 * k;
    if (length(px - p) < (0.7 + 1.2 * hash2(cell * 1.3 + f)) * k) { c = c + vec3<f32>(0.18); }
  }
  // 16 mm grain
  let g = hash2(floor(px / (2.2 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  c = c * (1.0 + g * 0.11) + vec3<f32>(g * 0.006);
  let v = (px / u.size - 0.5) * vec2<f32>(1.1, 0.8);
  c = c * (1.0 - dot(v, v) * 0.5) * u.p0.y;
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
