// The overlay: the cliff the divers stand on and the rocks in front, painted once on a cel of its own
// and laid over the sea's cels, as a studio laid a foreground "overlay" over the action so a thing could
// pass behind it. Its edges are the cel's cut, not ink: a background painter's work. u.p0 as bg.wgsl's.

// where the cliff's face is at height y (m from its foot): rough rock, the three ledges' lips standing
// out (12, 24 and the platform at 35), and the rocks at its foot the divers must clear
fn face(y: f32) -> f32 {
  var f = -1.5 + 0.35 * sin(y * 0.7) + 0.22 * sin(y * 1.9 + 1.0) + 0.3 * smoothstep(20.0, 34.0, y);
  for (var i = 0; i < 3; i = i + 1) {
    let h = array<f32, 3>(12.0, 24.0, 35.0)[i];
    if (y <= h && y > h - 1.4) { f = max(f, -0.3 - (h - y) * 0.9); }
  }
  if (y < 3.2) { f = max(f, 2.6 - max(y, 0.0) * 0.55 + 0.3 * sin(y * 4.0)); }
  return f;
}

fn top(x: f32) -> f32 {
  // the cliff's top: the platform, rising behind it with brush on it
  return 35.0 + max(-1.4 - x, 0.0) * 0.45 + 0.25 * noise2(vec2<f32>(x * 0.8, 3.0));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p0.z;
  var w = vec2<f32>((px.x - u.p0.x) / k, (u.p0.y - px.y) / k);
  // the cutaway drawn twice as deep as it is (cel.rs's DEEP)
  if (w.y < 0.0) { w.y = w.y * 0.5; }
  let aa = 1.2 / k;
  // the near rocks the crowd stands on, along the bottom
  let near = -3.7 + 0.35 * sin(w.x * 0.9) + 0.2 * sin(w.x * 2.3 + 2.0);
  let inn = smoothstep(near + aa, near - aa, w.y);
  if (inn > 0.0) {
    let s = noise2(w * vec2<f32>(0.8, 2.0));
    let c = mix(vec3<f32>(0.14, 0.09, 0.07), vec3<f32>(0.22, 0.14, 0.09), s);
    return vec4<f32>(c * inn, inn);
  }
  let f = face(w.y);
  let t = top(w.x);
  let a = smoothstep(f + aa, f - aa, w.x) * smoothstep(t + aa, t - aa, w.y);
  if (a <= 0.0) {
    // the pole at the cliff's top the flags hang from
    let pole = smoothstep(0.09 + aa, 0.09 - aa, abs(w.x + 2.6)) * step(34.9, w.y) * step(w.y, 37.5);
    return vec4<f32>(vec3<f32>(0.25, 0.16, 0.10) * pole, pole);
  }
  // the rock, painted flat as a background painter cut it for a cel overlay, in the cels' own manner:
  // a few big planes each one flat tone (the sunlit face along the edge, the rock behind it in its
  // own shade, a wedge of shadow under each ledge's lip), a thin ink seam here and there along the
  // strata, and an ink line round the cliff's edge
  let behind = f - 2.2 - 0.6 * sin(w.y * 0.31 + 1.0);
  var c = vec3<f32>(0.72, 0.43, 0.25);
  if (w.x > behind) { c = vec3<f32>(0.86, 0.55, 0.32); }
  let rim = step(f - 0.45, w.x);
  c = mix(c, vec3<f32>(1.0, 0.76, 0.48), rim);
  for (var i = 0; i < 3; i = i + 1) {
    let h = array<f32, 3>(12.0, 24.0, 35.0)[i];
    // the wedge: deep under the lip, narrowing back into the rock
    let deep = h - 0.25 - 3.2 * clamp(1.0 - (f - w.x) / 4.5, 0.25, 1.0);
    let under = step(deep, w.y) * step(w.y, h - 0.25);
    c = mix(c, vec3<f32>(0.42, 0.22, 0.14), under);
  }
  // the strata lie level: a seam about 0.08 m wide every 4 m or so, wavering a little, drawn only in
  // short pieces near the sunlit edge, so it reads as the rock's bedding and never as a cable across it
  let sv = w.y * 0.25 + 0.25 * noise2(w * 0.12);
  let seam = smoothstep(0.01 + 0.28 * aa, 0.01, abs(fract(sv) - 0.5))
    * step(0.6, noise2(vec2<f32>(floor(sv) * 2.3, w.x * 0.4)))
    * step(f - 4.0, w.x);
  c = mix(c, vec3<f32>(0.12, 0.07, 0.05), seam);
  let ink_edge = smoothstep(f - 0.08 - aa, f - 0.08, w.x) + smoothstep(t - 0.08 - aa, t - 0.08, w.y);
  c = mix(c, vec3<f32>(0.08, 0.05, 0.04), clamp(ink_edge, 0.0, 1.0));
  c = mix(c, c * vec3<f32>(0.55, 0.52, 0.55), step(w.y, 2.75));
  let barn = step(abs(w.y - 2.9), 0.16) * step(0.5, noise2(vec2<f32>(w.x * 6.0, 1.0)) + 0.3);
  c = mix(c, vec3<f32>(0.90, 0.86, 0.74), barn);
  // the ledges' tops, worn pale by the divers' feet
  for (var i = 0; i < 3; i = i + 1) {
    let h = array<f32, 3>(12.0, 24.0, 35.0)[i];
    let lip = smoothstep(0.25, 0.0, h - w.y) * step(w.y, h) * step(-3.2, w.x);
    c = mix(c, vec3<f32>(0.86, 0.72, 0.52), lip * 0.8);
  }
  // scrub on the top
  let scrub = smoothstep(0.6, 0.75, noise2(w * 1.4)) * smoothstep(t - 1.6, t - 0.3, w.y) * step(w.x, -1.6);
  c = mix(c, vec3<f32>(0.30, 0.42, 0.20), scrub);
  let tooth = noise2(px / (2.2 * u.p0.w)) - 0.5;
  c = c * (1.0 + 0.05 * tooth);
  return vec4<f32>(c * a, a);
}
