// The screen of the Chat Noir's shadow theatre, from the audience's side. Behind it, a flame; between the
// flame and the cloth, the hand-painted glass of the sky and sea, and the zinc on its three runners (`tex`,
// zinc.rs: red the runner nearest the screen, green the middle, blue the far one, alpha what is covered;
// covered but not darkened is a window of gel). What comes from the process, not a filter:
//   the glass: colours laid on by brush in horizontal strokes, uneven, the paint thicker in places; the
//     operator slides other glasses in front as the day goes (p0.x: the day, 0 afternoon, ~0.55 sunset,
//     ~0.75 night, ~0.95 dawn), and the night's stars are pricked through it, quivering in the heat
//   the flame: it flickers (p0.y) and is brightest at the middle of the screen, falling off at the edges
//   the zinc: black at the screen, greyer and softer farther back (the soft rims are cut into `tex`)
//   the cloth: a faint weave
// p0.z: pixels a point; p0.w: 1 for Reduce Motion. p1.x: the horizon (px), p1.y: time (s), p1.z: the
// ground line at the trunk's foot (px): below it the glass is painted as the bare red earth in front of
// the tree, where the goats lie; p1.w: the grass on it, 0 bare to 1 green after rain.

fn sky(day: f32, y: f32) -> vec3<f32> {
  // y: 0 at the top of the screen, 1 at the horizon
  let d_top = vec3<f32>(0.36, 0.58, 0.78);
  let d_hor = vec3<f32>(1.0, 0.8, 0.46);
  let s_top = vec3<f32>(0.34, 0.22, 0.45);
  let s_mid = vec3<f32>(0.88, 0.40, 0.26);
  let s_hor = vec3<f32>(1.0, 0.72, 0.32);
  let n_top = vec3<f32>(0.03, 0.05, 0.16);
  let n_hor = vec3<f32>(0.10, 0.15, 0.33);
  let w_top = vec3<f32>(0.26, 0.30, 0.50);
  let w_hor = vec3<f32>(0.96, 0.62, 0.55);
  let yy = clamp(y, 0.0, 1.0);
  let dayc = mix(d_top, d_hor, pow(yy, 1.6));
  let sun = mix(mix(s_top, s_mid, smoothstep(0.2, 0.75, yy)), s_hor, smoothstep(0.75, 1.0, yy));
  let night = mix(n_top, n_hor, yy * yy);
  let dawn = mix(w_top, w_hor, pow(yy, 1.4));
  // the glasses in turn: afternoon, sunset, night, dawn, afternoon
  let k = fract(day);
  var c = dayc;
  c = mix(c, sun, smoothstep(0.44, 0.56, k));
  c = mix(c, night, smoothstep(0.62, 0.72, k));
  c = mix(c, dawn, smoothstep(0.84, 0.9, k));
  c = mix(c, dayc, smoothstep(0.93, 1.0, k));
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.z, 1.0);
  let day = u.p0.x;
  let flick = u.p0.y;
  let hor = u.p1.x;
  let t = u.p1.y;
  let q = px / ppp;

  // the painted glass: sky above the horizon, the sea below it
  let y = px.y / max(hor, 1.0);
  var c = sky(day, y);
  // brush strokes: long, horizontal, uneven; the paint pooling here and there
  // (a brush a finger wide, laid along gently tilted lines, so no stroke is a straight scan line)
  let bq = vec2<f32>(q.x, q.y + 0.08 * q.x + 6.0 * noise2(q * 0.01));
  let stroke = noise2(vec2<f32>(bq.x * 0.006, bq.y * 0.035)) * 0.65 + noise2(vec2<f32>(bq.x * 0.015, bq.y * 0.07)) * 0.35;
  let pool = noise2(q * 0.012 + vec2<f32>(7.0, 3.0));
  c = c * (0.95 + 0.08 * stroke) * (0.96 + 0.06 * pool);

  // the sun, painted thick on the glass, low in the west and going down into the sea
  let k = fract(day);
  let sy = mix(0.22, 1.02, smoothstep(0.0, 0.62, k)) * hor;
  let sun_on = 1.0 - smoothstep(0.6, 0.64, k);
  let sp = vec2<f32>(size.x * 0.76, sy);
  let sr = size.x * 0.06;
  let sd = length((px - sp) * vec2<f32>(1.0, 1.0 + 0.4 * smoothstep(0.45, 0.6, k)));
  let disc = (1.0 - smoothstep(sr - 1.5 * ppp, sr + 1.5 * ppp, sd)) * sun_on * step(px.y, hor);
  let glow = exp(-sd / (sr * 2.2)) * 0.35 * sun_on;
  let suncol = mix(vec3<f32>(1.0, 0.9, 0.55), vec3<f32>(1.0, 0.5, 0.2), smoothstep(0.4, 0.6, k));
  c = mix(c, suncol, disc) + suncol * glow;

  // night: stars pricked through, quivering
  let night = smoothstep(0.62, 0.72, k) * (1.0 - smoothstep(0.86, 0.92, k));
  if (night > 0.0 && px.y < hor * 0.95) {
    let cell = floor(q / 26.0);
    let h = hash2(cell);
    let at = (cell + vec2<f32>(hash2(cell + 3.1), hash2(cell + 7.7)) * 0.8 + 0.1) * 26.0;
    let sdist = length(q - at);
    let tw = 0.65 + 0.35 * sin(t * (2.0 + 4.0 * h) + h * 40.0) * (1.0 - u.p0.w);
    let star = step(0.62, h) * exp(-sdist * sdist / (1.2 + 2.5 * (h - 0.62))) * tw;
    c += vec3<f32>(1.0, 0.92, 0.75) * star * night * 1.4;
  }

  // the sea below the horizon, painted wet into the sky's last stroke so no hard line divides them
  let ground = u.p1.z;
  let sea_k = smoothstep(hor - 0.006 * size.y, hor + 0.03 * size.y, px.y);
  if (sea_k > 0.0) {
    let depth = clamp((px.y - hor) / (size.y * 0.1), 0.0, 1.0);
    let seac = mix(sky(day, 1.0) * vec3<f32>(0.78, 0.82, 0.9), sky(day, 0.35) * vec3<f32>(0.62, 0.7, 0.8), depth);
    let streak = noise2(vec2<f32>(q.x * 0.012, q.y * 0.18));
    var sea = seac * (0.92 + 0.14 * streak);
    // the sun's road on the water
    let road = exp(-abs(px.x - sp.x) / (size.x * 0.05)) * sun_on * smoothstep(0.35, 0.6, k) * step(0.55, streak);
    sea += suncol * road * 0.4;
    c = mix(c, sea, sea_k);
  }
  // the earth in front of the tree: red-brown, dry, scuffed, lit as the sky is lit, darker nearer
  if (ground > 0.0 && px.y > ground - 2.0 * ppp) {
    let near = clamp((px.y - ground) / max(size.y - ground, 1.0), 0.0, 1.0);
    let lit = sky(day, 1.0);
    var earth = lit * mix(vec3<f32>(0.78, 0.52, 0.34), vec3<f32>(0.5, 0.3, 0.2), near);
    // after rain the earth greens, in patches first
    let greens = smoothstep(0.25, 0.75, noise2(q * 0.004) + 0.6 * u.p1.w - 0.2);
    let green = lit * mix(vec3<f32>(0.42, 0.5, 0.26), vec3<f32>(0.24, 0.32, 0.16), near);
    earth = mix(earth, green, u.p1.w * greens);
    let scuff = noise2(vec2<f32>(q.x * 0.02, q.y * 0.09)) * 0.6 + noise2(q * 0.06) * 0.4;
    let ek = smoothstep(ground - 2.0 * ppp, ground + 1.0 * ppp, px.y);
    c = mix(c, earth * (0.86 + 0.24 * scuff), ek);
  }

  // the flame behind: brightest mid-screen, falling to the edges, and flickering
  let uv = px / size;
  let r2 = length((uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 0.55));
  let lamp = (1.12 - 0.45 * r2 * r2) * flick;
  // the cloth's weave
  let weave = 1.0 + 0.012 * sin(q.x * 3.1) * sin(q.y * 3.1);
  // the flame is warm: it yellows the whole screen a little
  let light = c * lamp * weave * vec3<f32>(1.0, 0.95, 0.86);

  // the zinc
  let z = textureSample(tex, samp, uv);
  // the crown's plate is written half middle, half far: where the two are even, it is leaves
  let leaf = clamp(2.0 * min(z.g, z.b), 0.0, 1.0) * (1.0 - clamp(abs(z.g - z.b) * 4.0, 0.0, 1.0));
  let dark = clamp(z.r * 0.97 + z.g * 0.55 + z.b * 0.4, 0.0, 1.0);
  let gel = clamp(z.a - z.r - z.g - z.b, 0.0, 1.0);
  var out = light * (1.0 - dark);
  // a little of the lamp's red comes through the thin far plates' edges
  out += light * vec3<f32>(0.05, 0.0, -0.02) * z.b * (1.0 - leaf);
  // the leaves: a dense dark evergreen, the light through them the sky's, greened
  let leafc = light * vec3<f32>(0.2, 0.27, 0.19);
  out = mix(out, leafc, leaf);
  // a window of gel: the light behind, coloured by the gel (the fruit's yellow-green)
  let gelc = light * vec3<f32>(0.98, 0.86, 0.36);
  out = mix(out, gelc, gel);
  return vec4<f32>(out, 1.0);
}
