// The painted background, made once for the screen as a studio's background painter made one board for
// a scene: gouache on illustration board, the sky in a soft wash, the far sea in level brushstrokes with
// the sun's road of glitter, and the gulch's floor cut away in front, rock and sand. Nothing on it moves;
// the cels go over it. u.p0: the cliff's foot (px), the mean level (px), pixels a metre, points a pixel.

fn bedx(x: f32) -> f32 {
  return -2.4 + 1.5 * clamp((3.0 - x) / 3.0, 0.0, 1.0)
    + 0.25 * sin(1.7 * x) * clamp((x - 3.0) / 4.0, 0.0, 1.0) + 0.15 * sin(3.1 * x + 1.0);
}

// a brush's streak: noise long along `dir`, so each wash shows its strokes
fn streak(w: vec2<f32>, along: f32, across: f32) -> f32 {
  return noise2(vec2<f32>(w.x / along, w.y / across)) * 0.6 + noise2(vec2<f32>(w.x / (along * 0.37), w.y / (across * 0.41)) + 7.0) * 0.4;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p0.z;
  var w = vec2<f32>((px.x - u.p0.x) / k, (u.p0.y - px.y) / k);
  // the cutaway drawn twice as deep as it is (cel.rs's DEEP)
  if (w.y < 0.0) { w.y = w.y * 0.5; }
  let horizon = 23.0;
  var c: vec3<f32>;
  if (w.y > horizon) {
    // the sky: warm over the sea, cooler up; the sun low in it
    let h = clamp((w.y - horizon) / 24.0, 0.0, 1.0);
    c = mix(vec3<f32>(1.0, 0.84, 0.56), vec3<f32>(0.80, 0.90, 0.98), pow(h, 0.7));
    // clouds: a few long soft strokes, pink in the sun
    let cl = smoothstep(0.55, 0.75, streak(w + vec2<f32>(0.0, 3.0), 9.0, 0.7)) * smoothstep(26.0, 30.0, w.y) * smoothstep(41.0, 35.0, w.y);
    c = mix(c, vec3<f32>(0.98, 0.66, 0.56), cl * 0.75);
    let sun = vec2<f32>(13.5, 26.8);
    let d = length(w - sun);
    c = mix(c, vec3<f32>(1.0, 0.97, 0.78), smoothstep(2.3, 2.1, d));
    c = c + vec3<f32>(0.10, 0.07, 0.02) * exp(-d * 0.25) * step(2.2, d);
    // a far headland on the horizon
    let hill = 0.9 * smoothstep(-1.0, 3.0, w.x - 15.0) * (1.0 - 0.3 * noise2(vec2<f32>(w.x * 0.4, 0.0)));
    if (w.y < horizon + hill) { c = vec3<f32>(0.55, 0.50, 0.58); }
  } else {
    // the far sea, darker as it comes near, in level strokes; the sun's road on it
    let near = clamp((horizon - w.y) / 22.0, 0.0, 1.0);
    c = mix(vec3<f32>(0.66, 0.82, 0.86), vec3<f32>(0.28, 0.56, 0.68), pow(near, 0.6));
    let s = streak(w, 3.0 + 6.0 * (1.0 - near), 0.18 + 0.5 * near);
    c = c * (0.9 + 0.2 * s);
    let road = exp(-((w.x - 13.5) * (w.x - 13.5)) / ((1.2 + 6.0 * near) * (1.2 + 6.0 * near)));
    let glint = smoothstep(0.62, 0.8, streak(w * vec2<f32>(1.0, 3.0), 1.5, 0.12)) * road;
    c = mix(c, vec3<f32>(1.0, 0.86, 0.55), glint * 0.85);
  }
  // the gulch's floor, cut away in front: sand on the rock
  let bed = bedx(w.x);
  if (w.y < bed) {
    let sand = smoothstep(bed - 0.35, bed - 0.05, w.y);
    let strata = streak(w * vec2<f32>(1.0, 1.0) + vec2<f32>(w.y * 0.6, 0.0), 2.5, 0.35);
    let rock = mix(vec3<f32>(0.55, 0.32, 0.20), vec3<f32>(0.75, 0.48, 0.30), strata);
    c = mix(rock, vec3<f32>(0.97, 0.80, 0.52), sand);
  }
  // the board's tooth, under every wash
  let tooth = noise2(px / (2.2 * u.p0.w)) - 0.5;
  c = c * (1.0 + 0.05 * tooth);
  return vec4<f32>(c, 1.0);
}
