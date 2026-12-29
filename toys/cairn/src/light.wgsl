// The scene's light (after scene.wgsl): the sky, the hills north-east of the summit and the summit's own
// ground behind (fs_back), then each stone, lowest first (fs_stone), shadowed where the mask of the stones
// lies between them and the sun. The camera looks north-east, so the low winter sun stands behind it on the
// right: the stones' faces toward it take it, their left sides and the joints between them go into deep
// shadow, and the cairn's shadow runs long to the left across the snow. The wind is westerly: from the
// left, a little behind.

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

// the sky: bright toward the horizon, the cloud deck in perspective (big overhead, small and flat toward
// the hills), carried right and away on the westerly; a cloud's body and underside grey, its edge
// toward the sun lit; on a day of cloud on the hill the deck is low and heavy, and snow hangs from it
fn sky(w: vec2<f32>) -> f32 {
  let h = u.view.w;
  let a = max(w.y - h, 0.0);
  var e = 1.2 - 0.12 * clamp(a / 3.0, 0.0, 1.0) + 0.05 * clamp(w.x, -1.5, 1.5);
  let dist = 1.0 / (a + 0.1);
  let drift = u.more.y;
  let cp = vec2<f32>(w.x * dist * 1.7 - drift * 1.7, dist * 3.2 - drift * 1.2);
  let warp = vec2<f32>(fbm(cp * 0.6 + 4.0), fbm(cp * 0.6 + 9.0)) - 0.5;
  let c = fbm(cp * 0.8 + warp * 1.4);
  let heavy = u.weather.z;
  let cover = 0.6 - 0.2 * heavy - 0.1 * u.weather.w;
  let mass = smoothstep(cover - 0.06, cover + 0.1, c);
  let body = fbm(cp * 2.1 + 1.7 + warp);
  // lit where the cloud thins toward the sun's side, grey in its thick middle and underside
  let lit = smoothstep(0.08, 0.0, c - cover) * 0.3;
  let tone = 0.5 + 0.3 * body - 0.18 * heavy + lit;
  e = mix(e, tone, mass);
  // showers: grey veils hanging from the deck, leaning with the wind
  let veil = smoothstep(0.45, 0.75, fbm(vec2<f32>((w.x - 0.3 * a) * 1.4 - drift * 2.0, a * 0.4)));
  e = mix(e, 0.78, u.weather.w * veil * 0.6);
  // the haze low over the hills
  return mix(e, 1.12, exp(-a * 6.0) * 0.55);
}

// a tor on a far plateau's skyline: a squat block of granite standing up from it (m)
fn tors(x: f32, every: f32, tall: f32) -> f32 {
  let p = x * every;
  let id = floor(p);
  let f = fract(p);
  let has = step(0.62, hash2(vec2<f32>(id, 3.1)));
  let wide = 0.12 + 0.2 * hash2(vec2<f32>(id, 7.7));
  let mid = 0.3 + 0.4 * hash2(vec2<f32>(id, 1.3));
  let k = smoothstep(wide, wide * 0.7, abs(f - mid));
  // stepped tops: the blocks of a tor lie in courses
  let course = floor(k * 2.99) / 2.0;
  return has * tall * (0.6 + 0.4 * hash2(vec2<f32>(id, 9.2))) * course;
}

// the near hills' line (Beinn Mheadhoin's broad back and the ridges beside it): their tops (m)
fn mid_line(x: f32) -> f32 {
  return u.view.w - 0.06 - 0.07 * fbm(vec2<f32>(x * 0.9 + 7.0, 1.3)) + 0.03 * sin(x * 1.5 + 0.4) + tors(x + 4.0, 3.0, 0.014);
}
// where the summit's own ground drops out of sight, a stone's throw off
fn brow(x: f32) -> f32 {
  return u.view.w - 0.27 - 0.04 * fbm(vec2<f32>(x * 0.7 + 1.0, 5.0)) - 0.015 * x;
}

// the hills east of the summit: the far plateau of Ben Avon on the skyline with its tors, pale with the
// distance; nearer, the snow on broad backs, dark crags and gullies, the north (left) flank of each rise
// in shadow; and below them the far side of the glen, darker, the cloud on the hill drifting across
fn far_land(w: vec2<f32>) -> f32 {
  let h = u.view.w;
  let x = w.x;
  let far = h - 0.012 - 0.012 * fbm(vec2<f32>(x * 0.5 + 2.0, 0.5)) + tors(x, 7.0, 0.009);
  let mid = mid_line(x);
  if (w.y > far) {
    return sky(w);
  }
  var v: f32;
  if (w.y > mid) {
    let snowy = smoothstep(0.4, 0.62, fbm(vec2<f32>(x * 7.0, w.y * 70.0)));
    v = mix(0.45, 0.8, snowy);
    v = mix(v, 1.05, 0.3);
  } else {
    let slope = (mid_line(x + 0.02) - mid_line(x - 0.02)) / 0.04;
    let shadow = smoothstep(0.0, 0.5, slope);
    let below = mid - w.y;
    let gully = fbm(vec2<f32>(x * 16.0 + w.y * 6.0, w.y * 55.0));
    let crag = smoothstep(0.52, 0.66, gully) * smoothstep(0.0, 0.03, below);
    v = mix(0.72, 0.14, crag) * (1.0 - 0.5 * shadow);
    // lower, the glen's far wall in its own shadow
    v = mix(v, 0.16 + 0.22 * gully, smoothstep(0.05, 0.16, below));
    v = mix(v, 1.0, 0.12);
  }
  // cloud on the hill: banks of it carried across on the wind, and a veil over all on a day in cloud
  let fog = u.weather.z;
  let bank = smoothstep(0.5, 0.78, fbm(vec2<f32>(x * 1.1 - u.more.y * 2.4, w.y * 7.0 + 2.0)));
  return mix(v, 1.08, fog * (0.06 + 0.6 * bank));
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
  // each block rounded: its faces toward the sun (right, and nearer) lit, the far and left ones in shade
  let toward = cells2(p + vec2<f32>(0.06, -0.05));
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
    let lodged = smoothstep(0.62, 0.48, fbm(w * 7.0 + 3.0) - snow * 4.0);
    v = mix(v, 0.62 + 0.15 * noise(w * 70.0), lodged);
  }
  return v;
}

@fragment fn fs_back(i: VO) -> @location(0) vec4<f32> {
  let w = world_of(i.pos.xy);
  var e = 0.0;
  if (w.y > brow(w.x)) {
    e = far_land(w);
  } else {
    e = summit(w, i.pos.xy);
  }
  // inside the cairn: the dark between its stones
  let top = core_top(w.x);
  if (abs(w.x) < 0.98 && w.y < top && w.y > ground(w.x) - 0.05) {
    let k = smoothstep(top - 0.03, top - 0.12, w.y);
    let rub = cells2(w * 26.0);
    let small = smoothstep(0.02, 0.1, rub.y - rub.x) * (0.03 + 0.07 * rub.z);
    e = mix(e, 0.012 + small, k * (1.0 - banked(w)));
  }
  e = joint(i.pos.xy, w, e);
  // (only on the snow close by: the hills are kilometres behind it)
  e *= 1.0 - 0.7 * held(w) * smoothstep(0.1, -0.2, w.y);
  return vec4<f32>(e, 1.0, 0.0, 1.0);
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

@fragment fn fs_stone(i: SO) -> @location(0) vec4<f32> {
  let s = st.s[i.k];
  let seed = s.b.y;
  let o = outline(s, i.w);
  let q = o.q;
  // its edge chipped and knobbled, a few millimetres in and out
  let d = o.d + 0.006 * (fbm(q * 30.0 + seed * 70.0) - 0.5) + 0.002 * (noise(q * 140.0 + seed * 9.0) - 0.5);
  let px = 1.0 / u.view.z;
  let own = f32(i.k) + 1.0;
  if (d > 0.5 * px) {
    // snow lying on its top, a cap standing up off it, lumpy, its edge toward the sun lit
    let cap = u.weather.x * 0.8 * smoothstep(0.55, 0.9, o.fw.y) * smoothstep(0.3, 0.6, fbm(o.q / max(s.a.w, 0.05) * 1.6 + seed * 40.0)) * max(s.a.w / 0.12, 1.0);
    if (cap > 0.003 && d < cap) {
      let k = smoothstep(cap, cap * 0.6, d);
      let white = (0.95 + 0.12 * o.fw.x + 0.05 * noise(i.w * 90.0)) * (1.0 - 0.45 * shade(i.pos.xy, own));
      return vec4<f32>(white * k, 0.0, 0.0, k);
    }
    let fe = feathers(s, o, i.w, d);
    if (fe.x < 0.01) { discard; }
    let ice = fe.y * (1.0 - 0.35 * shade(i.pos.xy, own));
    return vec4<f32>(ice * fe.x, 0.0, 0.0, fe.x);
  }
  let r = s.a.w;
  let depth = max(-d, 0.0);
  // a block of Cairngorm granite, weathered round: domed toward its middle, turned its own way, lumpy
  let t = clamp(depth / max(0.35 * r, 0.03), 0.0, 1.0);
  let slope = 1.5 * (1.0 - t) * (1.0 - t);
  let turn = (vec2<f32>(fract(seed * 13.7), fract(seed * 29.3)) - 0.5) * 0.9;
  let bump = vec2<f32>(fbm(q * 8.0 + seed * 40.0), fbm(q * 8.0 + seed * 40.0 + 5.3)) - 0.5;
  let grain = q * 60.0 + seed * 91.0;
  let knob = vec2<f32>(noise(grain) - 0.5, noise(grain + 7.0) - 0.5);
  // (its upper part is its top, turned to the sky; its lower part the face toward the camera)
  let up = 0.9 * smoothstep(-0.3, 0.7, dot(i.w - s.a.xy, vec2<f32>(0.0, 1.0)) / max(r, 0.02));
  let nrm = normalize(vec3<f32>(o.fw * slope + turn + 1.2 * bump + 0.2 * knob + vec2<f32>(0.0, up), 1.0));
  let dark = shade(i.pos.xy, own);
  let crack = cells2(q * 4.0 + seed * 23.0);
  // coarse granite: pink feldspar (dark to the silver), grey quartz, a speck of mica
  var alb = 0.24 + 0.24 * fract(seed * 7.31) + 0.1 * (fbm(q * 9.0 + seed * 30.0) - 0.5);
  alb += 0.1 * smoothstep(0.55, 0.85, noise(grain * 0.7)) - 0.1 * smoothstep(0.75, 0.95, noise(grain * 1.5 + 4.0));
  // lichen with the years: grey crust pale, the map lichen's yellow dark, ringed black
  let age = s.b.z * u.more.w;
  if (age > 6.0) {
    let grow = clamp((age - 6.0) / 60.0, 0.0, 1.0);
    let lc = cells(q * 30.0 + seed * 13.0 + 0.6 * vec2<f32>(fbm(q * 60.0), fbm(q * 60.0 + 3.0)));
    let size = 0.12 + 0.3 * grow;
    let on = step(lc.y, 0.08 + 0.3 * grow) * smoothstep(0.35, 0.55, fbm(q * 7.0 + seed * 3.0));
    let spot = smoothstep(size, size - 0.1, lc.x + 0.12 * noise(q * 160.0)) * on;
    let map = lc.y < 0.05 + 0.12 * grow;
    let crust = select(0.62, 0.14, map);
    let ring = smoothstep(0.03, 0.0, abs(lc.x - size + 0.03)) * on * select(0.0, 1.0, map);
    alb = mix(alb, crust, spot * 0.6);
    alb = mix(alb, 0.05, ring * 0.5);
  }
  let lit = max(dot(nrm, normalize(u.sun.xyz)), 0.0) * (1.0 - 0.92 * dark) * cloud(i.w);
  let sky = 0.05 + 0.25 * max(nrm.y, 0.0) + 0.05 * max(nrm.z, 0.0);
  var e = alb * (sky + 2.3 * lit * u.sun.w);
  e *= 1.0 - 0.5 * smoothstep(0.05, 0.0, crack.y - crack.x) * step(0.7, crack.z);
  // where it meets the stones round it: the joint goes dark into it
  let probe = o.fw * 0.016;
  let touch = max(step(0.5, abs(mask_at(i.pos.xy, probe) - own)) * step(0.5, mask_at(i.pos.xy, probe)),
    step(0.5, abs(mask_at(i.pos.xy, probe * 2.0) - own)) * step(0.5, mask_at(i.pos.xy, probe * 2.0)) * 0.6);
  e *= 1.0 - 0.8 * touch * (1.0 - smoothstep(0.0, 0.035, depth));
  // its underside, turned from the sky
  e *= 1.0 - 0.55 * smoothstep(0.0, -0.8, o.fw.y) * (1.0 - t);
  // snow lying along its upper faces, deeper in the hollows of its top
  // (patchy: some tops scoured bare by the wind, others holding a cap, thickest in a hollow)
  let drift = smoothstep(0.25, 0.6, fbm(q / max(r, 0.05) * 1.4 + seed * 40.0)) * (0.5 + 0.9 * fract(seed * 53.1));
  let snow = u.weather.x * max(r / 0.12, 1.0) * smoothstep(0.35, 0.85, o.fw.y) * drift;
  if (snow > 0.002) {
    let k = smoothstep(snow, snow * 0.4, depth);
    let white = (1.08 + 0.08 * o.fw.x) * (1.0 - 0.5 * dark);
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
  return vec4<f32>(e * a, 0.0, 0.0, a);
}
