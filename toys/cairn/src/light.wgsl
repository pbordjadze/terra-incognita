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
    if (id > 0.5 && abs(id - own) > 0.25) { s = max(s, 1.0 - f32(k) * 0.05); }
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

// the shadow of the stone in the hand on what is behind it: 0 none, 1 in it
fn held(w: vec2<f32>) -> f32 {
  if (u.hand.w < 0.5) { return 0.0; }
  let d = length((w - u.hand.xy) * vec2<f32>(1.0, 1.3));
  return smoothstep(u.hand.z, u.hand.z * 0.55, d);
}

// the clouds' shadows crossing the summit, carried on the wind
fn cloud(w: vec2<f32>) -> f32 {
  return 0.7 + 0.3 * smoothstep(0.3, 0.62, fbm(vec2<f32>(w.x * 0.22 - u.more.y * 0.8, w.y * 0.1 + 3.0)));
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
    s = max(s, smoothstep(0.0, 0.1, top - d * rise));
  }
  return s;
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
    let cover = s * lee * 12.0 - 0.6 * tall - rim * c.y * 0.15 + 0.3 * fbm(p * 0.7) - 0.2 + 0.5 * smoothstep(7.0, 3.0, dist);
    let white = smoothstep(0.0, 0.1, cover);
    let sg = vec2<f32>(g.x * 2.2 + 0.4 * fbm(g * 0.8), g.y * 7.0);
    let ridge = noise(vec2<f32>(sg.x * 0.6 + sg.y * 0.15, sg.y)) - 0.5;
    let snowlit = 0.9 + 0.24 * ridge + 0.06 * noise(p * 3.0);
    tone = mix(tone, snowlit * (0.82 + 0.25 * cloud(w)), white);
  }
  // far off, the blocks too small to tell: their mean
  tone = mix(tone, mix(0.3, 0.95, smoothstep(0.0, 0.01, s)), smoothstep(12.0, 26.0, dist) * 0.7);
  // the cairn's long shadow, and any stone's near it
  let sh = cairn_shadow(g.x, g.y);
  return tone * (1.0 - 0.58 * sh);
}

// snow banked against the cairn's foot by the wind, an uneven drift (0..1 how far a point is under it)
fn banked(w: vec2<f32>) -> f32 {
  let s = u.weather.x;
  if (s < 0.002 || abs(w.x) > 1.15 || w.y < ground(w.x) - 0.1) { return 0.0; }
  let tall = s * 2.6 * (0.5 + 0.8 * fbm(vec2<f32>(w.x * 3.0 + 5.0, 1.0))) * (1.0 + 0.6 * smoothstep(-0.2, 0.8, w.x));
  return smoothstep(0.03, -0.01, w.y - ground(w.x) - tall);
}

// the dark of a joint between stones: a point between two of them, or snow lodged there on a winter's day
fn joint(px: vec2<f32>, w: vec2<f32>, e: f32) -> f32 {
  // (only between stones: not under one)
  if (mask_at(px, vec2<f32>(0.0)) > 0.5 || banked(w) > 0.5) { return e; }
  let r = 0.024;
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
  }
  let ws = station(w);
  if (ws.y > 0.0) {
    e = mix(e, ws.x * cloud(w), ws.y);
    near = mix(near, 1.0 / 40.0, ws.y);
  }
  // inside the cairn: the dark between its stones
  let top = core_top(w.x);
  if (abs(w.x) < 0.98 && w.y < top && w.y > ground(w.x) - 0.05) {
    let k = smoothstep(top - 0.03, top - 0.12, w.y);
    let rub = cells2(w * 26.0);
    let small = smoothstep(0.02, 0.1, rub.y - rub.x) * (0.03 + 0.07 * rub.z);
    e = mix(e, 0.012 + small, k * (1.0 - banked(w)));
    near = 1.0 / 4.2;
  }
  e = joint(i.pos.xy, w, e);
  // (only on the snow close by: the hills are kilometres behind it)
  e *= 1.0 - 0.7 * held(w) * smoothstep(0.1, -0.2, w.y);
  return vec4<f32>(e, 1.0, near, 1.0);
}

// rime: feathers of ice grown out into the wind (the westerly, from the left) from a stone's
// windward faces, in rows up the face, each its own length, narrow at the root and fanning out, ragged at
// the tip, lit above and shadowed under. Its cover 0..1 and its light.
fn feathers(s: Stone, o: Outline, w: vec2<f32>, d: f32) -> vec2<f32> {
  let rime = u.weather.y;
  let side = smoothstep(0.15, 0.7, -o.fw.x);
  if (rime < 0.004 || side <= 0.0) { return vec2<f32>(0.0); }
  // (only out into the open air: not into the cairn, where the wind doesn't reach)
  let open = select(1.0, 0.0, abs(w.x) < 0.98 && w.y < core_top(w.x) - 0.05);
  let row = w.y / 0.034 + s.b.y * 17.0;
  let id = floor(row);
  let f = fract(row) - 0.5;
  let grows = step(0.45, hash2(vec2<f32>(id, s.b.y * 31.0))) * open;
  let len = rime * (0.3 + 0.7 * hash2(vec2<f32>(id, s.b.y * 97.0))) * side * grows;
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

// snow lying on a block's top face: how thick (m), a pillow between the top's corners, deepest on a
// flat top and none on a steep one, more on some stones than others (the wind scours some bare)
fn snow_on(s: Stone, o: Outline) -> f32 {
  let flat = smoothstep(0.5, 0.9, o.fw.y);
  let pillow = sqrt(max(4.0 * o.t * (1.0 - o.t), 0.0));
  let lumps = 0.55 + 0.9 * fbm(vec2<f32>(o.t * 5.0 + s.b.y * 40.0, s.b.y * 9.0));
  let kept = smoothstep(0.5, 0.75, fract(s.b.y * 53.1) + 0.25 * smoothstep(0.004, 0.03, u.weather.x));
  return u.weather.x * 0.8 * max(s.a.w / 0.12, 1.0) * flat * pillow * lumps * kept * step(-0.5, s.b.w);
}

// lichen on a block's face, with its years: the grey crusts pale to the silver, the map lichen's yellow dark,
// each thallus ringed in black where it meets the next. (albedo, how much of it there is)
fn lichen(q: vec2<f32>, seed: f32, age: f32) -> vec2<f32> {
  if (age < 6.0) { return vec2<f32>(0.0); }
  let grow = clamp((age - 6.0) / 60.0, 0.0, 1.0);
  let lc = cells(q * 26.0 + seed * 13.0 + 1.2 * vec2<f32>(fbm(q * 40.0), fbm(q * 40.0 + 3.0)));
  let size = 0.15 + 0.3 * grow * (0.5 + lc.y);
  let on = step(lc.y, 0.1 + 0.4 * grow) * smoothstep(0.42, 0.55, fbm(q * 5.0 + seed * 3.0));
  let lobes = 0.16 * noise(q * 220.0) + 0.1 * noise(q * 90.0);
  let spot = smoothstep(size, size - 0.06, lc.x + lobes) * on;
  let map = lc.y < 0.06 + 0.16 * grow;
  let crust = select(0.66 + 0.1 * noise(q * 300.0), 0.12, map);
  let ring = smoothstep(0.025, 0.0, abs(lc.x + lobes - size + 0.02)) * on;
  return vec2<f32>(mix(crust, 0.04, ring * 0.8), max(spot, ring * 0.8));
}

@fragment fn fs_stone(i: SO) -> @location(0) vec4<f32> {
  let s = st.s[i.k];
  let seed = s.b.y;
  let o = outline(s, i.w);
  let q = o.q;
  let r = s.a.w;
  // its edge chipped, a few millimetres in and out, the corners still sharp
  let d = o.d + 0.004 * (fbm(q * 30.0 + seed * 70.0) - 0.5) + 0.0015 * (noise(q * 140.0 + seed * 9.0) - 0.5);
  let px = 1.0 / u.view.z;
  let own = f32(i.k) + 1.0;
  // (how near: the cairn's stones at the cairn, a boulder in front at its own distance)
  let near = select(1.0 / 4.2, (u.view.w - s.a.y) / (4.2 * u.view.w), s.b.w < -0.5);
  let cap = snow_on(s, o);
  if (d > 0.5 * px) {
    // the snow on its top stands up off it, a pillow, lumpy, its upper side lit by the sky and the sun
    if (cap > 0.003 && d < cap) {
      let k = smoothstep(cap, cap - 1.5 * px, d);
      let up = d / cap;
      let white = (0.98 + 0.12 * up - 0.08 * o.fw.x * sign(u.sun.x) + 0.04 * noise(i.w * 90.0)) * (1.0 - 0.45 * shade(i.pos.xy, own));
      return vec4<f32>(white * k, 0.0, near * k, k);
    }
    let fe = feathers(s, o, i.w, d);
    if (fe.x < 0.01) { discard; }
    let ice = fe.y * (1.0 - 0.35 * shade(i.pos.xy, own));
    return vec4<f32>(ice * fe.x, 0.0, near * fe.x, fe.x);
  }
  let depth = max(-d, 0.0);
  let cs = cos(s.a.z);
  let sn = sin(s.a.z);
  let world = turned(cs, sn);
  // A block of Cairngorm granite, split along its joints: a broad face toward the camera (split once along a
  // joint of its own into two planes), and round it, sharp-edged, the faces it turns toward each side, the
  // top foreshortened to a band along its upper edges, the sides narrower.
  let upper = smoothstep(0.3, 0.7, o.fw.y);
  let band = mix(0.08, 0.22, upper) * r * (0.8 + 0.4 * fract(seed * 3.3));
  let edge = smoothstep(band + 0.7 * px, band - 0.7 * px, depth);
  let ang = seed * 40.0;
  let dir = vec2<f32>(cos(ang), sin(ang));
  let cut = dot(q / max(r, 0.02), dir) - (fract(seed * 7.7) - 0.5) * 0.7;
  let split = smoothstep(-0.6 * px / max(r, 0.02), 0.6 * px / max(r, 0.02), cut);
  let tilt = (vec2<f32>(fract(seed * 13.7), fract(seed * 29.3)) - 0.5) * vec2<f32>(2.0, 1.0) + dir * 0.6 * (split - 0.5);
  let front = normalize(vec3<f32>(world * tilt, 1.0));
  let side = normalize(vec3<f32>(o.fw, 0.7));
  let grain = q * 60.0 + seed * 91.0;
  let knob = vec2<f32>(noise(grain) - 0.5, noise(grain + 7.0) - 0.5);
  let nrm = normalize(mix(front, side, edge) + vec3<f32>(0.14 * knob + 0.1 * (vec2<f32>(fbm(q * 9.0 + seed * 40.0), fbm(q * 9.0 + seed * 47.0)) - 0.5), 0.0));
  let dark = shade(i.pos.xy, own);
  // coarse granite: pink feldspar (dark to the silver), grey quartz, a speck of mica
  var alb = 0.24 + 0.22 * fract(seed * 7.31) + 0.08 * (fbm(q * 9.0 + seed * 30.0) - 0.5);
  alb += 0.1 * smoothstep(0.55, 0.85, noise(grain * 0.7)) - 0.1 * smoothstep(0.75, 0.95, noise(grain * 1.5 + 4.0));
  // a stone newly laid: a fresh face, paler, before the weather's grime and the lichen darken it over the years
  alb += 0.22 * (1.0 - smoothstep(0.0, 8.0, s.b.z)) * step(-0.5, s.b.w);
  // lichen with the years, on the faces the weather reaches (not in the snow)
  let li = lichen(q, seed, s.b.z * u.more.w);
  alb = mix(alb, li.x, li.y * (1.0 - 0.6 * edge * upper));
  let lit = max(dot(nrm, normalize(u.sun.xyz)), 0.0) * (1.0 - 0.92 * dark) * cloud(i.w);
  let sky = 0.04 + 0.3 * max(nrm.y, 0.0) + 0.04 * max(nrm.z, 0.0);
  var e = alb * (sky + 2.4 * lit * u.sun.w);
  // the joint that splits its face, a dark line, and the arris between faces catching the light
  e *= 1.0 - 0.6 * smoothstep(1.2 * px / max(r, 0.02), 0.0, abs(cut)) * (1.0 - edge);
  let arris = smoothstep(1.2 * px, 0.0, abs(depth - band)) * max(dot(side, normalize(u.sun.xyz)), 0.0);
  e += 0.12 * arris * (1.0 - dark);
  // where it meets the stones round it: the joint goes dark into it
  let probe = o.fw * 0.016;
  let touch = max(step(0.5, abs(mask_at(i.pos.xy, probe) - own)) * step(0.5, mask_at(i.pos.xy, probe)),
    step(0.5, abs(mask_at(i.pos.xy, probe * 2.0) - own)) * step(0.5, mask_at(i.pos.xy, probe * 2.0)) * 0.6);
  e *= 1.0 - 0.8 * touch * (1.0 - smoothstep(0.0, 0.035, depth));
  // the snow lying on its top, over the edge a little, and the shadow under the snow's lip on its face
  if (cap > 0.003) {
    let lip = 0.35 * cap + 0.15 * band * upper;
    let k = smoothstep(lip, lip - 1.5 * px, depth);
    let under = smoothstep(lip + 0.012, lip, depth) * (1.0 - k);
    e *= 1.0 - 0.55 * under;
    let white = (1.0 - 0.1 * smoothstep(0.0, lip, depth) - 0.08 * o.fw.x * sign(u.sun.x)) * (1.0 - 0.5 * dark);
    e = mix(e, white, k);
  }
  // the rime's crust on its windward faces, where the wind reaches them (no stone just to windward), lumpy
  let windward = step(mask_at(i.pos.xy, vec2<f32>(-0.05, 0.0)), 0.5);
  let crust = min(u.weather.y, 0.03) * smoothstep(0.2, 0.8, -o.fw.x) * windward
    * smoothstep(0.3, 0.7, fbm(q * 25.0 + seed * 50.0)) * 1.6;
  if (crust > 0.002) {
    let rough = 0.8 + 0.3 * noise(q * 140.0);
    e = mix(e, rough * (1.0 - 0.3 * dark), smoothstep(crust, crust * 0.5, depth) * 0.9);
  }
  e *= 1.0 + 0.35 * max(s.b.w, 0.0);
  // (not its own shadow: the stone in the hand is the last drawn, and lit)
  e *= 1.0 - 0.75 * held(i.w) * step(s.b.w, 0.3);
  // the foot of the cairn in its drift
  e = mix(e, 0.92 + 0.06 * noise(i.w * 40.0), banked(i.w) * step(-0.5, s.b.w));
  var a = clamp(-d / (1.3 * px) + 0.5, 0.0, 1.0);
  // a boulder of the summit in front: its foot sunk in the drifted snow
  if (s.b.w < -0.5) {
    let foot = (i.w.y - s.a.y) / max(r, 0.02) + 0.25 * (fbm(i.w * 6.0 + seed * 9.0) - 0.5);
    a *= smoothstep(-0.35, -0.05, foot);
  }
  // (green: what of the scene is the ground and sky behind, for the exposure's spindrift)
  return vec4<f32>(e * a, 0.0, near * a, a);
}

// the stone's own turn, as a matrix from its frame to the world's
fn turned(cs: f32, sn: f32) -> mat2x2<f32> {
  return mat2x2<f32>(vec2<f32>(cs, sn), vec2<f32>(-sn, cs));
}
