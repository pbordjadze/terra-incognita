// The camera: the film was shot by computer, its cels laid over the décor and photographed without a lens,
// so nothing is added here, no grain, no gate, no glow; the drawing is shown as it was painted.
// u.p0: x the points' pixels.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let c = textureSampleLevel(tex, samp, px / u.size, 0.0).rgb;
  return vec4<f32>(c, 1.0);
}
