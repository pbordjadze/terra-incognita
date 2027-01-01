// The Animographe's dissolve and the camera after it. `tex` holds the last two drawings side by side (the
// left half one, the right the other). Between them a polariser turns: through the fixed one, the older
// drawing's light falls as cos² of the angle and the newer one's rises as sin² (Malus), so one drawing
// melts into the next without a cut, and between drawings there are always two, a little apart. Then the
// 35 mm colour print it was shot on: its grain, its weave in the gate, a light falling off to the corners.
// p0: the newer drawing's half (0 left, 1 right), the polariser's angle (0..1 of a quarter turn), the
// frame's number, pixels a point. p1.x: motion (0 with Reduce Motion).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let newer = u.p0.x;
  let turn = u.p0.y * 1.5707963;
  let f = u.p0.z;
  let k = u.p0.w;
  let m = u.p1.x;
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(0.7, 1.1) * k * m;
  let uv = clamp((px + weave) / u.size, vec2<f32>(0.0005), vec2<f32>(0.9995));
  let a = textureSampleLevel(tex, samp, vec2<f32>(uv.x * 0.5 + newer * 0.5, uv.y), 0.0).rgb;
  let b = textureSampleLevel(tex, samp, vec2<f32>(uv.x * 0.5 + (1.0 - newer) * 0.5, uv.y), 0.0).rgb;
  let s = sin(turn);
  let w = s * s;
  var c = a * w + b * (1.0 - w);
  // the lamp behind the strip, never quite steady
  c = c * (1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.025 * m);
  // the print's grain
  let g = hash2(floor(px / (1.5 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  c = c * (1.0 + g * 0.07);
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.7);
  c = c * (1.0 - dot(v, v) * 0.4);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
