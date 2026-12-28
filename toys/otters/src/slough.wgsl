// The background painting, made once a size: Elkhorn Slough from above, as an Iwerks background painter
// would have laid it in watercolour and gouache on board: the channel's water in washes, deeper and
// darker down its middle, paler over the mud of the shallows, with the long strokes of the brush running
// with the current; along each bank a strip of wet mud and then the pickleweed marsh, rusty red in the
// autumn, in dabs; a firm dark line where the water meets the mud. It never moves: what moves is on the
// cels over it, as in the cartoons.
// u.p0: x the bank's width (px), y 1 when the channel runs down the screen (0: across), z the seed.

fn fbm(q: vec2<f32>) -> f32 {
  var s = 0.0;
  var a = 0.5;
  var p = q;
  for (var k = 0; k < 4; k++) {
    s += a * noise2(p);
    p = p * 2.03 + vec2<f32>(5.2, 1.3);
    a *= 0.5;
  }
  return s;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let bank = u.p0.x;
  let down = u.p0.y > 0.5;
  // along the channel and across it (0 at one bank's edge of the screen, 1 at the other's)
  var along = px.y;
  var across = px.x / u.size.x;
  var wide = u.size.x;
  if (!down) {
    along = px.x;
    across = px.y / u.size.y;
    wide = u.size.y;
  }
  let k = wide / 400.0;
  let x = across * wide;
  // the bank's edge wanders a little, painted by hand
  let wob = (fbm(vec2<f32>(along / (60.0 * k), 1.7)) - 0.5) * 16.0 * k;
  let wob2 = (fbm(vec2<f32>(along / (60.0 * k), 8.3)) - 0.5) * 16.0 * k;
  let d0 = x - (bank + wob);
  let d1 = (wide - bank + wob2) - x;
  let d = min(d0, d1);
  // brush texture: long strokes with the channel
  let stroke = fbm(vec2<f32>(along / (90.0 * k), x / (7.0 * k)));
  let grain = noise2(px / (2.2 * k));
  var c: vec3<f32>;
  if (d > 0.0) {
    // water: the deep middle, the shallows over mud
    let mid = 1.0 - abs(across - 0.5) * 2.0;
    let deep = vec3<f32>(0.4, 0.6, 0.82);
    let shallow = vec3<f32>(0.72, 0.8, 0.86);
    c = mix(shallow, deep, smoothstep(0.0, 0.75, mid));
    c = c * (0.92 + 0.16 * stroke);
    // eelgrass beds, darker under the water
    let bed = smoothstep(0.62, 0.7, fbm(vec2<f32>(along / (140.0 * k), x / (70.0 * k)) + 3.0));
    c = mix(c, vec3<f32>(0.22, 0.4, 0.5), bed * 0.5 * smoothstep(0.1, 0.4, mid));
    // a pale wash right at the edge, where the mud shows through
    c = mix(c, vec3<f32>(0.72, 0.68, 0.62), (1.0 - smoothstep(0.0, 14.0 * k, d)) * 0.5);
  } else {
    let into = -d;
    // the wet mud strip, then the marsh
    let mud = vec3<f32>(0.55, 0.42, 0.32) * (0.92 + 0.16 * stroke);
    // the marsh in round dabs of the brush, each its own red or green, overlapping
    let n = fbm(px / (16.0 * k));
    var marsh = vec3<f32>(0.5, 0.42, 0.32);
    let g = px / (9.0 * k);
    let gi = floor(g);
    var best = 9.0;
    var pick = 0.0;
    for (var yy = -1; yy <= 1; yy++) {
      for (var xx = -1; xx <= 1; xx++) {
        let cell = gi + vec2<f32>(f32(xx), f32(yy));
        let ctr = cell + 0.5 + 0.8 * (vec2<f32>(hash2(cell), hash2(cell + 7.1)) - 0.5);
        let r = 0.55 + 0.35 * hash2(cell + 3.3);
        let dd = length(g - ctr) / r;
        if (dd < best) { best = dd; pick = hash2(cell + 11.0); }
      }
    }
    let red = vec3<f32>(0.84, 0.42, 0.28);
    let olive = vec3<f32>(0.58, 0.6, 0.38);
    let pale = vec3<f32>(0.86, 0.7, 0.5);
    let region = smoothstep(0.35, 0.65, fbm(px / (70.0 * k) + 9.0));
    var dabc = mix(olive, red, step(0.55 - 0.4 * (region - 0.5), pick));
    dabc = mix(dabc, pale, step(0.9, pick) * 0.6);
    marsh = mix(marsh, dabc * (0.9 + 0.15 * n), 1.0 - smoothstep(0.85, 1.0, best));
    c = mix(mud, marsh, smoothstep(9.0 * k, 16.0 * k, into + 4.0 * k * n));
    // the mud's wet shine near the water
    c = mix(c, vec3<f32>(0.62, 0.55, 0.45), (1.0 - smoothstep(0.0, 5.0 * k, into)) * 0.35);
  }
  // the painted line at the water's edge
  let line = 1.0 - smoothstep(0.6 * k, 1.6 * k, abs(d + 0.5 * k));
  c = mix(c, vec3<f32>(0.12, 0.1, 0.08), line * 0.85);
  // the board's tooth
  c = c * (0.97 + 0.06 * grain);
  return vec4<f32>(c, 1.0);
}
