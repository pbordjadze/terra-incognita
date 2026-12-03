// The Bolex over the glass: a 16 mm camera shooting one frame at a time down onto the plate, lit from
// underneath by a lamp focused through a pair of magnifying lenses (Petty's own machine), and the print
// shown back. `tex` is the plate as last composed: how much of the lamp each point lets through.
// p0: the frame (24 a second), the drawing (12 a second), pixels a point, motion (0 with Reduce Motion).
// p1: a lightning flash (0..1), unused.

fn lamp(px: vec2<f32>) -> vec3<f32> {
  // a small lamp focused up through lenses: a hot middle falling off to the plate's corners, warm tungsten
  let q = (px / u.size - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 0.62);
  let r2 = dot(q, q);
  let fall = 1.05 - 0.55 * r2;
  return vec3<f32>(1.0, 0.94, 0.80) * fall;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let d = u.p0.y;
  let k = u.p0.z;
  let m = u.p0.w;
  // the gate's weave: 16 mm never sits quite where the last frame did
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(1.2, 1.8) * k * m;
  // 16 mm blown up to a phone: a little soft (four taps a third of a point apart)
  let s = 0.35 * k;
  let at = (px + weave) / u.size;
  let e = vec2<f32>(s, s * 0.7) / u.size;
  var t = textureSampleLevel(tex, samp, at + e, 0.0).rgb + textureSampleLevel(tex, samp, at - e, 0.0).rgb;
  t = t + textureSampleLevel(tex, samp, at + vec2<f32>(e.x, -e.y), 0.0).rgb + textureSampleLevel(tex, samp, at - vec2<f32>(e.x, -e.y), 0.0).rgb;
  t = t * 0.25;
  var c = t * lamp(px);
  // lightning: the lamp turned up for a frame, the whole plate washed toward white
  c = mix(c, vec3<f32>(1.0, 0.98, 0.95), 0.55 * u.p1.x) * (1.0 + 0.25 * u.p1.x);
  // each single frame's exposure a little different (a spring-wound Bolex)
  c = c * (1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.05 * m);
  // dust on the glass, the same for both frames of a drawing, and now and then a hair
  let cell = floor(px / (64.0 * k));
  let h = hash2(cell + vec2<f32>(d * 0.31, d * 0.13));
  if (h > 0.982) {
    let o = (vec2<f32>(hash2(cell + d), hash2(cell - d)) + cell) * 64.0 * k;
    let r = (0.7 + 1.5 * hash2(cell * 1.3 + d)) * k;
    if (length(px - o) < r) { c = c * 0.4; }
  }
  if (h < 0.0015) {
    let o = (vec2<f32>(hash2(cell + 3.0 + d), hash2(cell + 5.0 - d)) + cell) * 64.0 * k;
    let q = px - o;
    let bend = q.y - sin(q.x / (8.0 * k)) * 5.0 * k;
    if (abs(bend) < 0.6 * k && abs(q.x) < 24.0 * k) { c = c * 0.5; }
  }
  // the print's grain, soft clumps at 16 mm, new each frame, strongest in the mid-tones
  let gp = px / (1.3 * k) + vec2<f32>(hash2(vec2<f32>(f, 3.0)), hash2(vec2<f32>(f, 4.0))) * 97.0;
  let g = (noise2(gp) + noise2(gp * 0.47 + 11.0) - 1.0) * 0.8;
  let lum = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c * (1.0 + g * 0.11 * (1.0 - abs(lum - 0.5)));
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
