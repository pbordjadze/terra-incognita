// The rostrum camera: the stack of board and cel photographed frame by frame onto 35 mm, and shown back.
// p0: the frame (24 a second), the drawing (12 a second), pixels a point, motion (0 with Reduce Motion).
// `tex` is the stack as last composed.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let d = u.p0.y;
  let k = u.p0.z;
  let m = u.p0.w;
  // the film's weave in the gate: a frame never sits quite where the last one did
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(0.9, 1.3) * k * m;
  var c = textureSampleLevel(tex, samp, (px + weave) / u.size, 0.0).rgb;
  // exposure flicker, frame to frame
  c = c * (1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.03 * m);
  // dust on the cel: specks and a hair, the same for both frames of a drawing
  let cell = floor(px / (70.0 * k));
  let h = hash2(cell + vec2<f32>(d * 0.37, d * 0.11));
  if (h > 0.985) {
    let o = (vec2<f32>(hash2(cell + d), hash2(cell - d)) + cell) * 70.0 * k;
    let r = (0.8 + 1.6 * hash2(cell * 1.3 + d)) * k;
    if (length(px - o) < r) { c = c * 0.45; }
  }
  if (h < 0.0012) {
    let o = (vec2<f32>(hash2(cell + 3.0 + d), hash2(cell + 5.0 - d)) + cell) * 70.0 * k;
    let q = px - o;
    let bend = q.y - sin(q.x / (9.0 * k)) * 6.0 * k;
    if (abs(bend) < 0.7 * k && abs(q.x) < 26.0 * k) { c = c * 0.55; }
  }
  // the grain of the print
  let g = hash2(floor(px / (1.6 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  c = c * (1.0 + g * 0.06);
  // a light falling off toward the corners
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.75);
  c = c * (1.0 - dot(v, v) * 0.35);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
