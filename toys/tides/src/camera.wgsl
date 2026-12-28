// The camera over the glass: the plate as painted, lit from below through its paint, shot a frame at a time.
// Where the paint is thin the light comes through warm; the pastel's grains and the sand catch it; the glass
// keeps its dust; the lamp is a little brighter under the middle; the film's exposure breathes frame to frame.
// p0: the frame (24 a second), the drawing (12 a second), pixels a point, motion (0 with Reduce Motion).
// `tex` is the plate.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let d = u.p0.y;
  let k = u.p0.z;
  let m = u.p0.w;
  var c = textureSampleLevel(tex, samp, px / u.size, 0.0).rgb;
  // the light table: brighter under the middle, warm
  let r = (px / u.size - vec2<f32>(0.5, 0.55)) * vec2<f32>(1.1, 0.8);
  let lamp = 1.06 - dot(r, r) * 0.5;
  // light through thin paint blooms a little; thick, dark paint holds it back
  let thin = smoothstep(0.55, 0.95, max(c.r, max(c.g, c.b)));
  c = c * lamp * vec3<f32>(1.03, 1.0, 0.95) + vec3<f32>(0.05, 0.04, 0.02) * thin;
  // the pastel's grain on glass: where pigment is missing, the lamp shows through
  let g = hash2(floor(px / (1.3 * k)) + vec2<f32>(d * 0.37, 0.0));
  if (g > 0.996) { c = mix(c, vec3<f32>(1.0, 0.97, 0.88), 0.2); }
  // dust on the glass, the same through each drawing
  let cell = floor(px / (90.0 * k));
  let h = hash2(cell + vec2<f32>(17.0, 3.0));
  if (h > 0.985) {
    let o = (vec2<f32>(hash2(cell + 1.3), hash2(cell + 7.1)) + cell) * 90.0 * k;
    if (length(px - o) < (0.7 + 1.3 * hash2(cell * 2.3)) * k) { c = c * 0.6; }
  }
  // the film's grain and its exposure breathing
  let grain = hash2(floor(px / (1.7 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  c = c * (1.0 + grain * 0.05 * m + (hash2(vec2<f32>(f, 5.0)) - 0.5) * 0.025 * m);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
