// The frame: the camera's two passes over one piece of film. First the background painting (t0, printed
// by ground.wgsl), then, rewound, the figures' sheet for this drawing, painted the same way (paraffin, then
// ink over the whole sheet, black where nothing is) and exposed at less than full strength, so the figures
// are light laid over the background, semi-transparent where they are dark. Then the print: Eastmancolor's
// warm contrast, its grain new each frame, the gate's slight weave and the lamp's slight flicker.
// t1: the figures' wax (premultiplied crayon colour); t2: their inks (premultiplied).
// p0.x: pixels a point; p0.y: the drawing's paper seed; p0.zw: the weave (px); p1.x: the frame number;
// p1.y: the flicker (1 = none); p1.z: how hard the figures are exposed; p1.w: 1 for Reduce Motion.

// cold-pressed watercolour paper: its grain a couple of points across (a hand's crayon catches on it in
// flecks that size, not in a fine speckle), with a coarser lie of the sheet under it
fn tooth(q: vec2<f32>, sd: f32) -> f32 {
  return noise2(q * 0.42 + vec2<f32>(sd * 13.0, sd * 7.0)) * 0.5
       + noise2(q * 0.15 + vec2<f32>(sd * 3.0, 11.0)) * 0.3
       + noise2(q * 0.9 + vec2<f32>(5.0, sd * 17.0)) * 0.2;
}

fn backdrop(px: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p0.x, 1.0);
  let still = u.p1.w;
  let p = px + u.p0.zw * (1.0 - still);
  let uv = clamp(p / u.size, vec2<f32>(0.0), vec2<f32>(1.0));
  let bg = textureSample(t0, samp, uv).rgb;

  let q = p / ppp;
  let h = tooth(q, u.p0.y);
  let wx = textureSample(t1, samp, uv);
  // a hard stroke's wax is solid: the tooth shows only where the hand pressed lightly
  let wax = clamp(wx.a * 1.3, 0.0, 1.2);
  let crayon = wx.rgb / max(wx.a, 0.001);
  let ink = textureSample(t2, samp, uv);
  // the tooth's height spread to 0..1: a rubbing of strength w covers its highest w of it
  let hn = clamp((h - 0.5) * 3.2 + 0.5, 0.0, 1.0);
  let dep = smoothstep(1.0 - wax, 1.0 - wax + 0.12, hn);
  // ink over the whole sheet: the figure's own colours, black ink everywhere else
  // (the second sheet's own black wash is uneven too: its brushwork is a faint second texture over the
  // whole frame, as a double exposure carries it)
  let wash2 = 0.03 + 0.05 * noise2(q * 0.02 + vec2<f32>(u.p0.y * 0.1, 5.0)) * (1.0 - h * 0.6);
  let col = ink.rgb + (1.0 - ink.a) * vec3<f32>(wash2, wash2 * 0.9, wash2 * 0.85);
  let take = (1.0 - 0.93 * dep) * (0.8 + 0.35 * (1.0 - h));
  let paper = vec3<f32>(0.96, 0.93, 0.85);
  var fig = paper * mix(vec3<f32>(1.0), col, clamp(take, 0.0, 1.0));
  fig = mix(fig, paper * crayon * (0.88 + 0.12 * hn), dep);

  // two exposures add their light
  var c = bg * 0.88 + fig * u.p1.z;
  // the print's shoulder: light piles up softly, never clips flat
  c = c / (1.0 + 0.32 * c);
  c = c * 1.22;
  // Eastmancolor's warmth
  c = c * vec3<f32>(1.02, 0.995, 0.95);
  // grain, new each frame, strongest in the middle tones
  let cell = floor(px / (1.1 * ppp));
  let e = u.p1.x;
  let g = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c + vec3<f32>(g * 0.016 * (0.3 + 2.2 * lum * (1.0 - lum)) * (1.0 - 0.6 * still));
  c = c * u.p1.y;
  // the projector's fall-off at the corners
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.8);
  c = c * (1.0 - 0.35 * dot(v, v));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
