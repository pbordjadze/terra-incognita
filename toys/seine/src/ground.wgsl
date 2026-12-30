// The ground of the poster, painted once: the sky, the sea and the sand, each laid in courses of flat
// brush strokes across the cloth, as a sign painter fills a big field: a loaded brush of the colour the
// course needs, the next course a little over the last, every stroke's bristles showing. The clouds are
// worked in on top with short curved strokes, white over the blue, their undersides greyed.
// u.p0: x the points' pixels, y the horizon (fraction of height), z the water's edge, w a seed.

fn grad3(a: vec3<f32>, b: vec3<f32>, c: vec3<f32>, t: f32) -> vec3<f32> {
  if (t < 0.5) { return mix(a, b, t * 2.0); }
  return mix(b, c, t * 2.0 - 1.0);
}

// A course of strokes: which course a pixel is in, where in it (0..1 across), and a stroke's own number.
struct Course { idx: f32, across: f32, id: f32, along: f32 };
fn course(px: vec2<f32>, tall: f32, long: f32, tilt: f32) -> Course {
  let y = px.y + px.x * tilt + (noise2(vec2<f32>(px.x / (long * 0.7), px.y / tall)) - 0.5) * tall * 0.7;
  let idx = floor(y / tall);
  let across = fract(y / tall);
  let shift = hash2(vec2<f32>(idx, 3.1)) * long;
  let x = px.x + shift;
  let id = floor(x / long);
  return Course(idx, across, id, fract(x / long));
}

// The bristles' streaks in a stroke: fine lanes along it, each its own tone.
fn bristles(px: vec2<f32>, tall: f32, c: Course, tilt: f32) -> f32 {
  let lane = floor(c.across * max(tall * 0.45, 4.0));
  let h = hash2(vec2<f32>(lane + c.idx * 31.0, c.id));
  let along = noise2(vec2<f32>(px.x / (tall * 3.0) + lane * 1.7, lane));
  return (h - 0.5) * 0.10 + (along - 0.5) * 0.06;
}

fn sky(px: vec2<f32>, ppp: f32, hor: f32) -> vec3<f32> {
  let t = clamp(px.y / (u.size.y * hor), 0.0, 1.0);
  let tall = 9.0 * ppp;
  let c = course(px, tall, 70.0 * ppp, 0.03);
  // the course is one colour across its stroke (the painter's brush loaded once), with a jitter
  let ty = clamp((c.idx + 0.5) * tall / (u.size.y * hor), 0.0, 1.0);
  let tt = mix(t, ty, 0.7) + (hash2(vec2<f32>(c.idx, c.id)) - 0.5) * 0.035;
  var col = grad3(vec3<f32>(0.07, 0.22, 0.58), vec3<f32>(0.22, 0.52, 0.82), vec3<f32>(0.99, 0.80, 0.52), clamp(tt, 0.0, 1.0));
  col = col * (1.0 + bristles(px, tall, c, 0.03));
  // the clouds: cumulus heaps, each a row of round puffs on a flat base, lit from the upper left and
  // worked with short strokes that follow each puff's curve
  for (var k = 0; k < 3; k = k + 1) {
    let fk = f32(k);
    let base_y = (0.13 + 0.05 * fk + hash2(vec2<f32>(fk, 4.0)) * 0.03) * u.size.y;
    let cx = (0.17 + fk * 0.34 + (hash2(vec2<f32>(fk, 9.0)) - 0.5) * 0.1) * u.size.x;
    let span = (0.16 + 0.06 * hash2(vec2<f32>(fk, 2.0))) * u.size.x;
    var inside = 0.0;
    var shade = 0.0;
    var ang = 0.0;
    for (var j = 0; j < 6; j = j + 1) {
      let fj = f32(j);
      let t = fj / 5.0 - 0.5;
      let r = span * (0.30 - 0.22 * abs(t) * 1.4 + 0.08 * hash2(vec2<f32>(fk, fj)));
      let c = vec2<f32>(cx + t * span * 1.6, base_y - r * (0.55 + 0.25 * hash2(vec2<f32>(fj, fk))));
      let d = px - c;
      let e = length(d) / r;
      let lump = (noise2(px / (6.0 * ppp)) - 0.5) * 0.06;
      if (e < 1.0 + lump && px.y < base_y) {
        inside = 1.0;
        let n = d / max(length(d), 1e-3);
        let lit = clamp(0.55 - dot(n, vec2<f32>(0.6, 0.8)) * 0.5 + (1.0 - e) * 0.2, 0.0, 1.0);
        shade = max(shade, lit);
        ang = atan2(d.y, d.x);
      }
    }
    if (inside > 0.0) {
      let under = smoothstep(base_y - span * 0.12, base_y, px.y);
      var white = mix(vec3<f32>(0.66, 0.70, 0.84), vec3<f32>(1.0, 0.99, 0.95), shade);
      white = mix(white, vec3<f32>(0.62, 0.62, 0.74), under * 0.7);
      // strokes along each puff's curve
      let lane = floor(length(px - vec2<f32>(cx, base_y)) / (2.5 * ppp));
      let st = hash2(vec2<f32>(lane, floor(ang * 6.0))) - 0.5;
      white = white * (1.0 + st * 0.07);
      col = white;
    }
  }
  return col;
}

fn sea(px: vec2<f32>, ppp: f32, hor: f32, shore: f32) -> vec3<f32> {
  let y0 = u.size.y * hor;
  let y1 = u.size.y * shore;
  let t = clamp((px.y - y0) / (y1 - y0), 0.0, 1.0);
  // nearer, the courses are taller (the perspective of the swell)
  let tall = mix(3.0, 12.0, t * t) * ppp;
  let c = course(px, tall, mix(40.0, 90.0, t) * ppp, 0.0);
  let tt = t + (hash2(vec2<f32>(c.idx, c.id)) - 0.5) * 0.08;
  var col = grad3(vec3<f32>(0.03, 0.16, 0.38), vec3<f32>(0.04, 0.42, 0.55), vec3<f32>(0.20, 0.66, 0.62), clamp(tt, 0.0, 1.0));
  col = col * (1.0 + bristles(px, tall, c, 0.0) * 1.3);
  // white touches where the swell catches the sky
  let glint = hash2(vec2<f32>(c.idx * 1.3, c.id * 7.0 + floor(c.along * 5.0)));
  if (glint > 0.93 && c.across > 0.35 && c.across < 0.6) { col = mix(col, vec3<f32>(0.9, 0.96, 0.95), 0.7); }
  return col;
}

fn sand(px: vec2<f32>, ppp: f32, shore: f32) -> vec3<f32> {
  let y1 = u.size.y * shore;
  let t = clamp((px.y - y1) / (u.size.y - y1), 0.0, 1.0);
  let tall = mix(5.0, 14.0, t) * ppp;
  let c = course(px, tall, 55.0 * ppp, -0.06);
  let jit = (hash2(vec2<f32>(c.idx, c.id)) - 0.5) * 0.06;
  // the wet sand at the water's edge, darker and holding the sky
  let wet = 1.0 - smoothstep(0.0, 0.07, t + jit * 0.4);
  var col = mix(vec3<f32>(0.90, 0.72, 0.46), vec3<f32>(0.80, 0.58, 0.36), smoothstep(0.1, 1.0, t));
  col = col * (1.0 + jit) * (1.0 + bristles(px, tall, c, -0.06));
  col = mix(col, vec3<f32>(0.52, 0.50, 0.50), wet * 0.8);
  // the sand's grain: small dabs of a darker and a lighter tone
  let g = hash2(floor(px / (2.5 * ppp)));
  if (g > 0.965) { col = col * 0.86; }
  if (g < 0.02) { col = col * 1.08; }
  return col;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = u.p0.x;
  let hor = u.p0.y;
  let shore = u.p0.z;
  let y = px.y / u.size.y;
  var col = vec3<f32>(0.0);
  if (y < hor) {
    col = sky(px, ppp, hor);
  } else if (y < shore + (noise2(vec2<f32>(px.x / (30.0 * ppp), 1.0)) - 0.5) * 0.004) {
    col = sea(px, ppp, hor, shore);
  } else {
    col = sand(px, ppp, shore);
  }
  return vec4<f32>(col, 1.0);
}
