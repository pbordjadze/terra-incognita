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
  // the rock: ochre and brown in slanting strata, lit warm at its edge by the low sun on the right
  // dry-brush strokes slanting down the strata, a smaller brush over them, and the cracks between
  let n1 = noise2(vec2<f32>(w.x * 0.7 + w.y * 0.9, w.y * 3.2));
  let n2 = noise2(vec2<f32>(w.x * 2.1 - w.y * 1.3, w.y * 6.0) + 11.0);
  let b1 = smoothstep(0.42, 0.5, n1);
  let b2 = smoothstep(0.5, 0.58, n2);
  var c = mix(vec3<f32>(0.62, 0.34, 0.20), vec3<f32>(0.92, 0.58, 0.34), 0.25 + 0.45 * b1 + 0.3 * b2);
  let crack = 1.0 - smoothstep(0.0, 0.015, abs(noise2(vec2<f32>(w.x * 0.9, w.y * 0.35) + 3.0) - 0.5));
  c = mix(c, vec3<f32>(0.42, 0.22, 0.13), crack * 0.45);
  let rim = smoothstep(f - 0.9, f - 0.05, w.x);
  c = mix(c, vec3<f32>(1.0, 0.78, 0.50), rim * 0.65);
  c = c * mix(0.72, 1.0, smoothstep(-2.0, 30.0, w.y));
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
