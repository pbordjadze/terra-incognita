// The rostrum camera photographing the cel stack onto 35 mm colour negative, printed: the frame's small
// weave in the gate, the print's grain (new every frame, coarser in the shadows), the lamp's slight flicker
// and the lens's fall-off at the corners. p0 = (weave x px, weave y px, frame, flicker), p1.x = still.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let still = u.p1.x;
  let at = (px + u.p0.xy) / u.size;
  var c = textureSampleLevel(tex, samp, clamp(at, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0).rgb;
  let frame = u.p0.z;
  let g = hash2(floor(px / 1.6) + vec2<f32>(frame * 0.71, frame * 1.37)) - 0.5;
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c * (1.0 + g * (0.07 - 0.03 * lum) * (1.0 - 0.6 * still));
  // the dyes: a slightly warm print, its blacks lifted, its whites not quite white
  c = vec3<f32>(0.025, 0.02, 0.03) + c * vec3<f32>(0.96, 0.94, 0.9);
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.8);
  c = c * (1.0 - 0.28 * dot(v, v)) * u.p0.w;
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
