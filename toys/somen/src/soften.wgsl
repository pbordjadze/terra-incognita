// The background set back behind the cels, out of the rostrum lens's focus, as the grounds of Kumo to
// Chūrippu are: the gorge far off as soft as mist, its lights blooming into round glows; the bank behind
// the guests softer than they are; the terrace's boards, nearly in the cels' plane, almost sharp. Done
// once, when the background is painted. p0: the stage's left (px), its width (px), the height (px).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let y = px.y / max(u.p0.z, 1.0);
  // how far out of focus (px): the gorge, the bank, the boards
  let far = mix(0.011, 0.006, smoothstep(0.38, 0.47, y));
  let r = mix(far, 0.0015, smoothstep(0.68, 0.74, y)) * u.p0.z;
  var sum = vec3<f32>(0.0);
  var wsum = 0.0;
  // a disc of samples laid on the golden angle; the lights weigh more, as a lens's out-of-focus highlights
  // spread into bright rounds
  for (var i = 0; i < 40; i = i + 1) {
    let k = (f32(i) + 0.5) / 40.0;
    let a = f32(i) * 2.39996;
    let o = vec2<f32>(cos(a), sin(a)) * sqrt(k) * r;
    let c = textureSample(tex, samp, (px + o) / u.size).rgb;
    let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
    let w = 1.0 + 6.0 * smoothstep(0.62, 0.95, l);
    sum = sum + c * w;
    wsum = wsum + w;
  }
  return vec4<f32>(sum / wsum, 1.0);
}
