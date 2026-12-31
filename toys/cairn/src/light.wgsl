// The scene's light (after scene.wgsl and far.wgsl): the sky, the land beyond the summit and the summit's
// own ground behind (fs_back), then each stone, lowest first (fs_stone), shadowed where the mask of the
// stones lies between them and the sun. The camera looks north-west, so the low winter sun stands behind it
// on the left: the stones' faces toward it and their left sides take it, their right sides, their
// undersides and the joints between them go into deep shadow, and the cairn's shadow runs long to the
// right across the snow. The wind is westerly: from the left, a little ahead.
// Each pass also writes how near what it shows is (one over its distance, in its blue channel), for the
// lens's focus in the print.

@group(0) @binding(2) var mask: texture_2d<f32>;

// whether something of the mask lies toward the sun from this pass pixel, other than stone `own`: 0 lit, 1 dark
// (`reach`: how far toward the sun it looks, in metres of the picture)
fn shade_over(px: vec2<f32>, own: f32, reach: f32) -> f32 {
  let l = normalize(vec2<f32>(u.sun.x, -u.sun.y) + vec2<f32>(0.0, -1e-4));
  let size = vec2<i32>(u.res);
  let step = u.view.z * (u.res.x / u.full.x) * reach / 10.0;
  var s = 0.0;
  for (var k = 1; k <= 10; k++) {
    let q = vec2<i32>(px + l * step * f32(k));
    if (q.x < 0 || q.y < 0 || q.x >= size.x || q.y >= size.y) { continue; }
    let id = textureLoad(mask, q, 0).r;
    // (a stone's foot buried in the drift throws no shadow: only what stands out of the snow)
    if (id > 0.5 && abs(id - own) > 0.25 && banked(world_of(vec2<f32>(q) + 0.5)) < 0.5) {
      s = max(s, 1.0 - f32(k) * 0.05);
    }
  }
  return s;
}
fn shade(px: vec2<f32>, own: f32) -> f32 {
  return shade_over(px, own, 0.16);
}

// the mask's stone at a pass pixel moved by `m` metres of the picture (0: none)
fn mask_at(px: vec2<f32>, m: vec2<f32>) -> f32 {
  let k = u.view.z * (u.res.x / u.full.x);
  let q = vec2<i32>(px + vec2<f32>(m.x, -m.y) * k);
  let size = vec2<i32>(u.res);
  if (q.x < 0 || q.y < 0 || q.x >= size.x || q.y >= size.y) { return 0.0; }
  return textureLoad(mask, q, 0).r;
}
// the same, but nothing where the drift lies over the stone (its buried foot presses and shades no snow)
fn standing_at(px: vec2<f32>, m: vec2<f32>) -> f32 {
  let id = mask_at(px, m);
  if (id < 0.5) { return 0.0; }
  return select(id, 0.0, banked(world_of(px + vec2<f32>(m.x, -m.y) * u.view.z * (u.res.x / u.full.x))) > 0.5);
}

// the shadow of the stone in the hand on what is behind it: 0 none, 1 in it
fn held(w: vec2<f32>) -> f32 {
  if (u.hand.w < 0.5) { return 0.0; }
  let d = length((w - u.hand.xy) * vec2<f32>(1.0, 1.3));
  return smoothstep(u.hand.z, u.hand.z * 0.55, d);
}

// the clouds' shadows crossing the summit, carried on the wind: a cloud's edge comes over the sun and the
// light on the summit goes down, slowly over a few seconds, its soft edge crossing the picture with the
// wind, and comes back as it passes (only the sun's share: the sky's light under it stays)
fn cloud(w: vec2<f32>) -> f32 {
  return 0.62 + 0.38 * smoothstep(0.32, 0.6, fbm(vec2<f32>(w.x * 0.14 - u.more.y * 2.2, w.y * 0.06 + 3.0)));
}

// whether the cairn's shadow lies on a ground point (X across, Z away, m): the ray from it toward the sun
// passes under the cairn's top somewhere (the cairn a round heap whose front stands on the line 4.2 m off)
fn cairn_shadow(X: f32, Z: f32) -> f32 {
  let flat = vec2<f32>(u.sun.x, -u.sun.z);
  let run = max(length(flat), 0.05);
  let dir = flat / run;
  let rise = max(u.sun.y, 0.05) / run;
  let tall = max(u.more.x, 1.0) / 1.2;
  var s = 0.0;
  for (var k = 1; k <= 22; k++) {
    let d = f32(k) * 0.35;
    let at = vec2<f32>(X, Z - 5.1) + dir * d;
    let top = core_top(length(at)) * tall * step(length(at), 0.98);
    // (soft: the sun's disc and the snow's own scatter blur its edge, more the further it runs)
    s = max(s, smoothstep(-0.04 * d, 0.1 + 0.05 * d, top - d * rise));
  }
  return s;
}

// the walkers' track to the cairn: the line their feet took up from the plateau, past where the next stone
// was put down for whoever comes, to the cairn's foot (X across, Z away, m)
fn track(z: f32) -> f32 {
  return -0.12 - 0.42 * smoothstep(1.0, 3.0, z) + 0.3 * smoothstep(3.0, 4.3, z);
}

// footprints in the snow, trodden up the track to the cairn by the walkers who built it, each walker's its
// own stride and drifted over more the longer ago: each print a hollow a boot long, its near wall (facing away
// from the low sun behind the camera) in shade, its far wall lit, its rim a little heaped (the snow's light,
// as a factor)
fn trodden(g: vec2<f32>, snow: f32) -> f32 {
  if (g.y > 4.15 || g.y < 0.5) { return 1.0; }
  var f = 1.0;
  for (var k = 0; k < 4; k++) {
    let kf = f32(k);
    let half = 0.33 + 0.04 * hash2(vec2<f32>(kf, 1.7));
    let phase = hash2(vec2<f32>(kf, 4.3)) * half;
    let lane = (hash2(vec2<f32>(kf, 9.1)) - 0.5) * 0.22;
    // (the older walkers' prints drifted in: shallower and softer; the fresh snow fills them all a little)
    let held = (1.0 - 0.22 * kf) * smoothstep(0.08, 0.0, snow - 0.02 * kf);
    let n0 = floor((g.y - phase) / half);
    for (var j = -1; j <= 1; j++) {
      let n = n0 + f32(j);
      let z = phase + (n + 0.5) * half;
      let side = select(-1.0, 1.0, (i32(n) & 1) == 0);
      let jit = vec2<f32>(hash2(vec2<f32>(n, kf * 3.0 + 1.0)), hash2(vec2<f32>(n, kf * 3.0 + 2.0))) - 0.5;
      let x = track(z) + lane + side * 0.1 + 0.03 * jit.x;
      let turn = 0.12 * side + 0.2 * jit.y;
      let d = g - vec2<f32>(x, z + 0.04 * jit.y);
      let q = vec2<f32>(cos(turn) * d.x - sin(turn) * d.y, sin(turn) * d.x + cos(turn) * d.y);
      let soft = 0.25 + 0.2 * kf;
      let e = length(q / vec2<f32>(0.055, 0.135)) + 0.18 * (noise(g * 70.0 + kf * 5.0) - 0.5);
      let hollow = smoothstep(1.0, 1.0 - soft, e);
      // the near wall's shade, the far wall's light, and the heaped rim round it
      let wall = mix(0.5, 1.04, smoothstep(-0.1, 0.12, q.y));
      let rim = smoothstep(1.0 + 0.5 * soft, 1.05, e) * (1.0 - hollow);
      let v = mix(1.0 + 0.06 * rim, wall, hollow);
      f = min(f, mix(1.0, v, held));
    }
  }
  return f;
}

// the summit's own ground, a plane going away from the camera: granite slabs and blocks, nearer ones
// larger, snow lying between them, drifted deeper in the cairn's lee and wind-carved into ridges
fn summit(w: vec2<f32>, px: vec2<f32>) -> f32 {
  let below = max(u.view.w - w.y, 0.02);
  let dist = 4.2 * (u.view.w - ground(w.x)) / below;
  let g = vec2<f32>(w.x * dist / 4.2, dist);
  let warp = vec2<f32>(fbm(g * 1.3), fbm(g * 1.3 + 9.0)) - 0.5;
  let p = (g + 0.35 * warp) * vec2<f32>(3.4, 4.2) + vec2(13.0, 0.0);
  let c3 = cells2(p);
  let c2 = cells2(p * 2.6 + 5.0);
  let c = vec2<f32>(c3.y - c3.x, c3.z);
  // the cracks between the blocks dark, each block's face lit by how it lies, small stones between
  let rim = smoothstep(0.03, 0.16, c.x) * (0.6 + 0.4 * smoothstep(0.02, 0.1, c2.y - c2.x));
  var tone = mix(0.03, 0.3 + 0.22 * c.y, rim) * (0.8 + 0.3 * noise(p * 9.0));
  tone *= 1.0 - 0.45 * smoothstep(0.6, 0.8, fbm(p * 3.0 + c.y * 7.0));
  // each block rounded: its faces toward the sun (left, and nearer) lit, the far and right ones in shade
  let toward = cells2(p + vec2<f32>(0.08 * sign(u.sun.x), -0.05));
  let bevel = clamp(((c3.y - c3.x) - (toward.y - toward.x)) * 9.0, -0.7, 0.9) * rim;
  tone *= (0.55 + 0.7 * max(u.sun.y, 0.1) + 0.3 * smoothstep(0.1, 0.4, c.x) + 0.9 * bevel) * cloud(w);
  let s = u.weather.x;
  if (s > 0.002) {
    let lee = 1.0 + 1.4 * smoothstep(0.0, 1.0, w.x) * smoothstep(3.2, 1.2, w.x);
    // the tallest blocks stand out of it, their tops blown clear
    let tall = smoothstep(0.68, 0.8, c.y) * smoothstep(0.05, 0.2, c.x);
    let cover = s * lee * 12.0 - 0.6 * tall - rim * c.y * 0.15 + 0.3 * fbm(p * 0.7) - 0.2 + 0.5 * smoothstep(7.0, 3.0, dist)
      // (and round the cairn, its foot drifted over: the blocks a few metres off it buried, not dark slivers
      // of them seen edge-on through the snow)
      + 0.8 * smoothstep(10.0, 6.5, dist) * smoothstep(3.0, 1.8, abs(g.x));
    let white = smoothstep(0.0, 0.1, cover);
    let sg = vec2<f32>(g.x * 2.2 + 0.4 * fbm(g * 0.8), g.y * 7.0);
    let ridge = noise(vec2<f32>(sg.x * 0.6 + sg.y * 0.15, sg.y)) - 0.5;
    let snowlit = 0.9 + 0.24 * ridge + 0.06 * noise(p * 3.0);
    tone = mix(tone, snowlit * (0.82 + 0.25 * cloud(w)) * trodden(g, s), white);
  }
  // far off, the blocks too small to tell: their mean
  tone = mix(tone, mix(0.3, 0.95, smoothstep(0.0, 0.01, s)), smoothstep(12.0, 26.0, dist) * 0.7);
  // the cairn's long shadow, and any stone's near it
  // (on the snow the sky's light fills it: lighter than the shade inside the cairn, its far end lost in
  // the glare off the snow beyond)
  let sh = cairn_shadow(g.x, g.y) * smoothstep(9.0, 4.5, dist);
  return tone * (1.0 - 0.4 * sh);
}

// snow banked against the cairn's foot by the wind, an uneven drift (0..1 how far a point is under it)
fn banked(w: vec2<f32>) -> f32 {
  let s = u.weather.x;
  if (s < 0.002 || abs(w.x) > 1.15 || w.y < ground(w.x) - 0.1) { return 0.0; }
  // (heaped higher in tongues against the stones, a hand's width each, and its edge soft and ragged where it
  // thins out over them: never a ruled line along the foot)
  let tongues = 1.5 * (fbm(vec2<f32>(w.x * 11.0 + 2.0, 3.0)) - 0.5);
  let tall = s * 2.6 * (0.5 + 0.8 * fbm(vec2<f32>(w.x * 3.0 + 5.0, 1.0)) + tongues) * (1.0 + 0.6 * smoothstep(-0.2, 0.8, w.x));
  // (its edge crisp, a few pixels' fall: snow lies over a stone or doesn't, never a veil through which the
  // stone shows)
  let ragged = 0.05 * (fbm(w * 18.0 + 7.0) - 0.5);
  return smoothstep(0.012, -0.006, w.y - ground(w.x) - tall + ragged);
}

// the drift's own light: the summit's snow, the cloud's light on it, a faint wind-grain
fn drift_snow(w: vec2<f32>) -> f32 {
  return (0.93 + 0.05 * noise(w * 40.0)) * (0.82 + 0.25 * cloud(w));
}

// the dark of a joint between stones: a point between two of them, or snow lodged there on a winter's day
fn joint(px: vec2<f32>, w: vec2<f32>, e: f32) -> f32 {
  // (only between stones: not under one)
  if (mask_at(px, vec2<f32>(0.0)) > 0.5 || banked(w) > 0.5) { return e; }
  // (within the cairn's body the dark behind reaches wide; among the loose stones on its top, where the sky
  // shows through between them, only where two all but touch)
  let r = select(0.024, 0.013, w.y > core_top(w.x) - 0.03);
  let up = mask_at(px, vec2<f32>(0.0, r));
  let dn = mask_at(px, vec2<f32>(0.0, -r));
  let lf = mask_at(px, vec2<f32>(-r, 0.0));
  let rt = mask_at(px, vec2<f32>(r, 0.0));
  let a = mask_at(px, vec2<f32>(0.7 * r, 0.7 * r));
  let b = mask_at(px, vec2<f32>(-0.7 * r, -0.7 * r));
  let c = mask_at(px, vec2<f32>(-0.7 * r, 0.7 * r));
  let d = mask_at(px, vec2<f32>(0.7 * r, -0.7 * r));
  let between = max(max(step(0.5, up) * step(0.5, dn), step(0.5, lf) * step(0.5, rt)), max(step(0.5, a) * step(0.5, b), step(0.5, c) * step(0.5, d)));
  if (between < 0.5) { return e; }
  var v = 0.025 + 0.03 * noise(w * 90.0);
  // snow lodged in it here and there, where a stone below holds it and none hangs over it, grey in the
  // joint's shade
  let snow = u.weather.x;
  if (snow > 0.002 && dn > 0.5 && up < 0.5) {
    let lodged = smoothstep(0.56, 0.5, fbm(w * 9.0 + 3.0) - snow * 2.0);
    v = mix(v, 0.62 + 0.15 * noise(w * 70.0), lodged);
  }
  return v;
}

// what a stone lying on the summit's snow does to it: its shadow, cast away from the camera and a little to
// the right (the sun behind on the left), and the dark close under its foot where it sits in the snow
fn on_snow(px: vec2<f32>, w: vec2<f32>) -> f32 {
  // (not inside the cairn's own dark, which has its own)
  if (abs(w.x) < 0.98 && w.y < core_top(w.x) && w.y > ground(w.x) - 0.05) { return 1.0; }
  // (dark close under the stone and fading out along the shadow's length: a shade it casts, never an
  // offset copy of its outline, which on the snow reads as a see-through ghost of a stone)
  let hit = shade_over(px, 0.0, 0.14);
  let gone = clamp((1.0 - hit) / 0.05 / 10.0, 0.0, 1.0);
  let thrown = step(0.01, hit) * (1.0 - gone) * (1.0 - gone);
  // (the snow pressed down and shaded close round where it sits, fading out over a few centimetres)
  var foot = 0.0;
  for (var k = 1; k <= 5; k++) {
    let up = f32(k) * 0.009;
    let near = 1.0 - f32(k - 1) * 0.18;
    foot = max(foot, near * step(0.5, standing_at(px, vec2<f32>(0.0, up))));
    foot = max(foot, 0.6 * near * step(0.5, standing_at(px, vec2<f32>(up * 1.4, up * 0.6))));
    foot = max(foot, 0.4 * near * step(0.5, standing_at(px, vec2<f32>(-up * 1.4, up * 0.6))));
  }
  return (1.0 - 0.48 * thrown) * (1.0 - 0.4 * foot);
}

@fragment fn fs_back(i: VO) -> @location(0) vec4<f32> {
  let w = world_of(i.pos.xy);
  var e = 0.0;
  // (how near: one over the distance, 0 for the far land and sky)
  var near = 0.0;
  if (w.y > brow(w.x)) {
    e = far_land(w);
  } else {
    e = summit(w, i.pos.xy);
    near = max(u.view.w - w.y, 0.0) / (4.2 * max(u.view.w - ground(w.x), 0.05));
    e *= on_snow(i.pos.xy, w);
  }
  // inside the cairn: the dark between its stones
  let top = core_top(w.x);
  if (abs(w.x) < 0.98 && w.y < top && w.y > ground(w.x) - 0.05) {
    let k = smoothstep(top - 0.03, top - 0.12, w.y);
    let rub = cells2(w * 26.0);
    let small = smoothstep(0.02, 0.1, rub.y - rub.x) * (0.03 + 0.07 * rub.z);
    e = mix(e, 0.012 + small, k);
    near = 1.0 / 4.2;
  }
  // the drift banked against its foot, the same snow over the dark between the stones as over them
  e = mix(e, drift_snow(w) * on_snow(i.pos.xy, w), banked(w));
  e = joint(i.pos.xy, w, e);
  // (only on the snow close by: the hills are kilometres behind it)
  e *= 1.0 - 0.7 * held(w) * smoothstep(0.1, -0.2, w.y);
  return vec4<f32>(e, 1.0, near, 1.0);
}

// rime: feathers of ice grown out into the wind (the westerly, from the left) from a stone's
// windward faces, in rows up the face, each its own length, narrow at the root and fanning out, ragged at
// the tip, lit above and shadowed under. Its cover 0..1 and its light.
fn feathers(s: Stone, o: Outline, w: vec2<f32>, d: f32) -> vec2<f32> {
  // (a month's rime on a summit cairn grows a few centimetres: longer reads as torn paper, not ice)
  let rime = min(u.weather.y, 0.04);
  let side = smoothstep(0.15, 0.7, -o.fr.x);
  if (rime < 0.004 || side <= 0.0) { return vec2<f32>(0.0); }
  // (only out into the open air: not into the cairn, where the wind doesn't reach)
  let open = select(1.0, 0.0, abs(w.x) < 0.98 && w.y < core_top(w.x) - 0.05);
  let row = w.y / 0.034 + s.b.y * 17.0;
  let id = floor(row);
  let f = fract(row) - 0.5;
  let grows = step(0.45, hash2(vec2<f32>(id, s.b.y * 31.0))) * open;
  let len = rime * (0.3 + 0.7 * hash2(vec2<f32>(id, s.b.y * 97.0))) * side * grows;
  // (a feather only once it has grown out a few pixels: shorter, a row of them read as a dashed seam)
  if (len < 4.0 / u.view.z) { return vec2<f32>(0.0); }
  let along = d / max(len, 1e-4);
  let ragged = along + 0.25 * noise(vec2<f32>(w.y * 300.0, id));
  if (ragged > 1.0) { return vec2<f32>(0.0); }
  let half = 0.1 + 0.28 * along;
  let cover = smoothstep(0.06, -0.04, abs(f) - half) * smoothstep(1.0, 0.8, ragged);
  // its upper side lit, its under side and the grain of its needles grey with shade
  let grain = noise(vec2<f32>(d * 400.0, w.y * 160.0));
  let light = mix(0.5, 1.12, smoothstep(-half, half * 0.6, f)) * (0.85 + 0.2 * grain);
  return vec2<f32>(cover, light);
}

// snow lying on a stone's top: how thick (m). It lies only on the faces that look up, and drifts toward
// the windward end (the wind from the left packs it there and scours the lee end bare); how much differs from
// stone to stone, from none on most of them in a light fall to a deep cushion on a few
fn snow_on(s: Stone, o: Outline, w: vec2<f32>) -> f32 {
  let flat = smoothstep(0.7, 0.95, o.fr.y);
  let seed = s.b.y;
  let lean = 0.2 + 0.5 * fract(seed * 23.7);
  let across = (w.x - s.a.x) / max(s.a.w, 0.02) + lean;
  let pillow = sqrt(max(1.0 - 1.6 * across * across, 0.0)) * smoothstep(-0.9, -0.2, -across - 0.1);
  let lumps = 0.4 + 1.1 * fbm(vec2<f32>(across * 4.0 + seed * 40.0, seed * 9.0));
  let kept = smoothstep(0.55, 1.0, fract(seed * 53.1) + 0.35 * smoothstep(0.004, 0.04, u.weather.x));
  let deep = 0.3 + 0.9 * fract(seed * 7.77);
  return u.weather.x * 0.6 * deep * max(s.a.w / 0.12, 1.0) * flat * pillow * lumps * kept;
}

// lichen on a block's face, with its years, and only on some stones (the weathered faces of the older
// ones): irregular blotches a few centimetres across, each its own grey, the map lichen's darker, each
// ringed in black where it meets the rock. (albedo, how much of it there is)
fn lichen(q: vec2<f32>, seed: f32, age: f32) -> vec2<f32> {
  if (age < 6.0 || fract(seed * 71.3) > 0.55) { return vec2<f32>(0.0); }
  let grow = clamp((age - 6.0) / 60.0, 0.0, 1.0);
  let warp = vec2<f32>(fbm(q * 18.0 + seed * 5.0), fbm(q * 18.0 + seed * 5.0 + 3.0)) - 0.5;
  let lc = cells(q * 9.0 + seed * 13.0 + 0.9 * warp);
  let size = (0.1 + 0.2 * grow) * (0.5 + lc.y);
  let on = step(lc.y, 0.2 + 0.45 * grow);
  let edge = lc.x + 0.12 * fbm(q * 60.0 + seed * 3.0);
  let spot = smoothstep(size, size - 0.1, edge) * on;
  let map = lc.y < 0.05 + 0.1 * grow;
  let crust = select(0.27 + 0.2 * fract(lc.y * 37.0) + 0.05 * fbm(q * 90.0), 0.13, map);
  let ring = smoothstep(0.02, 0.0, abs(edge - size + 0.02)) * on * select(0.3, 0.8, map);
  return vec2<f32>(mix(crust, 0.04, ring), max(spot * 0.75, ring));
}

@fragment fn fs_stone(i: SO) -> @location(0) vec4<f32> {
  let s = st.s[i.k];
  let seed = s.b.y;
  let o = outline(s, i.w);
  let q = o.q;
  let r = s.a.w;
  // its outline worn uneven, a centimetre or so in and out round the body, and pitted a little at its edge
  let d = o.d + 0.012 * r * (fbm(q / max(r, 0.02) * 2.0 + seed * 70.0) - 0.5) + 0.001 * (noise(q * 140.0 + seed * 9.0) - 0.5);
  let px = 1.0 / u.view.z;
  let own = f32(i.k) + 1.0;
  // (how near: the cairn's stones at the cairn, a boulder in front at its own distance)
  let out = s.a.y < ground(s.a.x) - 0.1;
  let near = select(1.0 / 4.2, (u.view.w - s.a.y) / (4.2 * u.view.w), out);
  let cap = snow_on(s, o, i.w);
  // a stone laid in the last months: clean, no frost grown on it yet (the newest on the cairn, a friend's)
  let fresh = 1.0 - smoothstep(0.0, 0.5, s.b.z);
  if (d > 0.5 * px) {
    // the snow on its top stands up off it, a pillow, lumpy, its upper side lit by the sky and the sun
    if (cap > 0.003 && d < cap) {
      let k = smoothstep(cap, cap - 1.5 * px, d);
      let up = d / cap;
      let white = (0.98 + 0.12 * up - 0.08 * o.fr.x * sign(u.sun.x) + 0.04 * noise(i.w * 90.0)) * (1.0 - 0.45 * shade(i.pos.xy, own));
      return vec4<f32>(white * k, 0.0, near * k, k);
    }
    // (out into the open air only: a feather never grows over the face of the stone beside it)
    let other = mask_at(i.pos.xy, vec2<f32>(0.0));
    if (other > 0.5 && abs(other - own) > 0.5) { discard; }
    let fe = feathers(s, o, i.w, d) * vec2<f32>(1.0 - 0.8 * fresh, 1.0);
    if (fe.x < 0.01) { discard; }
    let ice = fe.y * (1.0 - 0.35 * shade(i.pos.xy, own));
    return vec4<f32>(ice * fe.x, 0.0, near * fe.x, fe.x);
  }
  let depth = max(-d, 0.0);
  // how deep its body is: the depth of its middle (its centre of mass lies at its own origin)
  let inr = max(-outline(s, s.a.xy).d, 0.012);
  let nrm = rounded(s, o, i.w, depth, inr);
  // (the sun behind the camera: a stone's shadow falls onto those just behind it and to its right, a few
  // centimetres, so its own face stays in the light but where the stone beside it overhangs)
  let dark = shade_over(i.pos.xy, own, 0.08);
  // weathered granite: its grain, its pits, the grime and the frost's rind (the weather's frost and snow lie
  // on it only as the rime's feathers off its windward edge and the snow on its top and in its joints: the
  // stone itself keeps its tone whatever the days)
  var alb = granite(q, seed);
  // lichen with the years, on the faces the weather reaches (not in the snow), less where the body turns
  // side-on at its worn edge
  let li = lichen(q, seed, s.b.z * u.more.w);
  alb = mix(alb, li.x, li.y * smoothstep(-0.4, 0.3, nrm.z - 0.5));
  let sun = normalize(u.sun.xyz);
  let lit = max(dot(nrm, sun), 0.0) * (1.0 - 0.92 * dark) * cloud(i.w);
  // the sky's light: most on what faces up, falling off over the body's turn, little under it
  let sky = 0.03 + 0.22 * clamp(0.5 + 0.5 * nrm.y, 0.0, 1.0) * (0.4 + 0.6 * max(nrm.z, 0.0));
  var e = alb * (sky + 2.2 * lit * u.sun.w);
  e *= 1.0 - 0.25 * facet_step(s, o) * smoothstep(0.004, 0.02, depth);
  // the body's own turn darkens into its underside and its worn edge, where the next stone's dark reaches
  e *= 0.72 + 0.28 * smoothstep(-0.2, 0.6, nrm.z) * smoothstep(-0.9, -0.1, nrm.y);
  // where it meets the stones round it: the joint goes dark into it
  let probe = o.fw * 0.016;
  let touch = max(step(0.5, abs(mask_at(i.pos.xy, probe) - own)) * step(0.5, mask_at(i.pos.xy, probe)),
    step(0.5, abs(mask_at(i.pos.xy, probe * 2.0) - own)) * step(0.5, mask_at(i.pos.xy, probe * 2.0)) * 0.6);
  e *= 1.0 - 0.8 * touch * (1.0 - smoothstep(0.0, 0.035, depth));
  // the snow lying on its top, over the edge a little, and the shadow under the snow's lip on its face
  if (cap > 0.003) {
    let lip = 0.35 * cap + 0.012;
    let k = smoothstep(lip, lip - 1.5 * px, depth);
    let under = smoothstep(lip + 0.012, lip, depth) * (1.0 - k);
    e *= 1.0 - 0.55 * under;
    let white = (1.0 - 0.1 * smoothstep(0.0, lip, depth) - 0.08 * o.fr.x * sign(u.sun.x)) * (1.0 - 0.5 * dark);
    e = mix(e, white, k);
  }
  // the rime's root along its windward edge, where the wind reaches it (no stone just to windward): a thin
  // grey-white seam a few millimetres in, where the feathers grow out from (never a bite into the face)
  let windward = step(mask_at(i.pos.xy, vec2<f32>(-0.05, 0.0)), 0.5);
  let root = smoothstep(0.004, 0.02, u.weather.y) * smoothstep(0.3, 0.8, -o.fr.x) * windward * (1.0 - fresh);
  if (root > 0.01) {
    let seam = 0.003 + 0.003 * noise(vec2<f32>(i.w.y * 200.0, seed));
    e = mix(e, (0.7 + 0.15 * noise(q * 140.0)) * (1.0 - 0.3 * dark), root * smoothstep(seam, seam * 0.4, depth) * 0.8);
  }
  e *= 1.0 + 0.35 * max(s.b.w, 0.0);
  // (not its own shadow: the stone in the hand is the last drawn, and lit)
  e *= 1.0 - 0.75 * held(i.w) * step(s.b.w, 0.3);
  // the foot of the cairn in its drift
  // (the snow lying over the stone's foot, as opaque as the drift round it, in the shade of any stone over
  // it; the rock just above it darker, wet where the snow has thawed off it, never a pale veil)
  let bank = banked(i.w) * step(-0.5, s.b.w);
  let wet = banked(i.w - vec2<f32>(0.0, 0.012)) * step(-0.5, s.b.w);
  e *= 1.0 - 0.35 * wet * (1.0 - bank);
  e = mix(e, drift_snow(i.w) * (1.0 - 0.3 * dark), bank);
  // a stone lying out on the snow in front (the next one, waiting): its foot sunk a little in it, the
  // snow's edge uneven along it
  if (out && u.weather.x > 0.002 && s.b.w < 0.3) {
    // (deeper on its windward side, where the wind has banked the snow against it)
    let sunk = 0.006 + 0.014 * fbm(vec2<f32>(i.w.x * 40.0, seed * 7.0)) + 0.025 * smoothstep(0.0, r, s.a.x - i.w.x);
    let bare = step(0.5, abs(mask_at(i.pos.xy, vec2<f32>(0.0, -sunk)) - own));
    // (the snow over its foot in the same shade as the snow pressed round it just under it (on_snow's
    // foot), not a pale lip over a dark line, which reads as the rim of a hole)
    let pressed = 0.9 * cloud(i.w) * 0.6;
    e = mix(e, pressed + 0.04 * noise(i.w * 60.0), bare * smoothstep(0.0, 0.01, u.weather.x));
  }
  let a = clamp(-d / (1.3 * px) + 0.5, 0.0, 1.0);
  // (green: what of the scene is the ground and sky behind, for the exposure's spindrift; below 0, a stone
  // the exposure takes whole at once: gfx.rs's WHOLE)
  let whole = select(0.0, -2.0, s.b.w < -0.5);
  return vec4<f32>(e * a, whole * a, near * a, a);
}

// the stone's own turn, as a matrix from its frame to the world's
fn turned(cs: f32, sn: f32) -> mat2x2<f32> {
  return mat2x2<f32>(vec2<f32>(cs, sn), vec2<f32>(-sn, cs));
}

// a frost-split stone's surface normal at a point: its face flat (a joint or bedding plane, tilted its own
// way, as the stone lies), broken into a few planar facets where the frost split it in steps, turning only in
// a narrow worn band at its edges, a little wider along its top where the upper bedding face shows; on it the
// grain's roughness and a few shallow pits where crystals came away
fn rounded(s: Stone, o: Outline, w: vec2<f32>, depth: f32, inr: f32) -> vec3<f32> {
  let seed = s.b.y;
  let r = max(s.a.w, 0.02);
  let up = smoothstep(0.55, 0.9, o.fr.y);
  let reach = min(inr * mix(0.25, 0.5, up), mix(0.012, 0.03, up) + 0.008 * fract(seed * 5.13));
  let k = 1.0 - clamp(depth / reach, 0.0, 1.0);
  let slope = mix(1.4, 2.4, up) * k;
  let tilt = (vec2<f32>(fract(seed * 13.7), fract(seed * 29.3)) - 0.5) * vec2<f32>(0.8, 0.6);
  var n = vec3<f32>(o.fr * slope + tilt, 1.0);
  // the facets: a few to a face, each its own plane, a faint step between them
  let q = o.q / r;
  let f = cells2(q * 1.2 + seed * 31.0);
  let facet = vec2<f32>(fract(f.z * 7.3), fract(f.z * 13.1)) - 0.5;
  n += vec3<f32>(0.25 * facet * (1.0 - k), 0.0);
  let grit = vec2<f32>(noise(o.q * 220.0 + seed * 9.0), noise(o.q * 220.0 + seed * 9.0 + 3.0)) - 0.5;
  n += vec3<f32>(0.1 * grit, 0.0);
  let pit = cells(o.q * 70.0 + seed * 17.0);
  let inpit = smoothstep(0.25, 0.1, pit.x) * step(pit.y, 0.08);
  let cs = cos(s.a.z);
  let sn = sin(s.a.z);
  let toward = cells_dir(o.q * 70.0 + seed * 17.0);
  n += vec3<f32>(turned(cs, sn) * toward * 0.4 * inpit, 0.0);
  return normalize(n);
}

// the faint step between two of a face's facets, as a darkening 0..1
fn facet_step(s: Stone, o: Outline) -> f32 {
  let f = cells2(o.q / max(s.a.w, 0.02) * 1.2 + s.b.y * 31.0);
  return smoothstep(0.035, 0.0, f.y - f.x);
}

// from a point to the nearest of `cells`'s points, as a direction
fn cells_dir(p: vec2<f32>) -> vec2<f32> {
  let i = floor(p);
  var best = 9.0;
  var to = vec2<f32>(0.0);
  for (var y = -1; y <= 1; y++) {
    for (var x = -1; x <= 1; x++) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = vec2<f32>(hash2(c), hash2(c + 17.3));
      let d = length(p - c - o);
      if (d < best) { best = d; to = c + o - p; }
    }
  }
  return to / max(length(to), 1e-5);
}

// weathered Cairngorm granite's albedo as the blue-sensitive negative sees it: pink feldspar dark, grey
// quartz paler, in a coarse grain; a weathered rind, blotched and grimed with the years; a pit's floor
// darker (a stone newly laid the same: it differs only in wearing no lichen or rime yet)
fn granite(q: vec2<f32>, seed: f32) -> f32 {
  var alb = 0.2 + 0.18 * fract(seed * 7.31);
  // the rind's blotches, a hand's width each, and the weather's stains run down its face
  alb += 0.16 * (fbm(q * 8.0 + seed * 30.0) - 0.5);
  alb -= 0.06 * smoothstep(0.55, 0.8, fbm(vec2<f32>(q.x * 40.0, q.y * 6.0) + seed * 23.0));
  // crystals: feldspar (dark), quartz (pale), a few millimetres to a centimetre
  let g = cells(q * 95.0 + seed * 91.0);
  alb += 0.08 * (g.y - 0.5) * smoothstep(0.5, 0.2, g.x);
  // grime in the pits and hollows
  let pit = cells(q * 70.0 + seed * 17.0);
  alb -= 0.05 * smoothstep(0.25, 0.05, pit.x) * step(pit.y, 0.08);
  return max(alb, 0.04);
}
