// The scene's light (after scene.wgsl): the hill behind (fs_back) and each stone, lowest first (fs_stone),
// shadowed where the mask of the stones lies between them and the sun.

@group(0) @binding(2) var mask: texture_2d<f32>;

// whether something of the mask lies toward the sun from this pass pixel, other than stone `own`: 0 lit, 1 dark
// (`reach`: how far toward the sun it looks, in metres of the picture: a stone's own neighbours, or the
// whole cairn's long shadow over the snow)
fn shade_over(px: vec2<f32>, own: f32, reach: f32) -> f32 {
  let l = normalize(vec2<f32>(u.sun.x, -u.sun.y) + vec2<f32>(0.0, -1e-4));
  let size = vec2<i32>(u.res);
  let step = u.view.z * (u.res.x / u.full.x) * reach / 10.0;
  var s = 0.0;
  for (var k = 1; k <= 10; k++) {
    let q = vec2<i32>(px + l * step * f32(k));
    if (q.x < 0 || q.y < 0 || q.x >= size.x || q.y >= size.y) { continue; }
    let id = textureLoad(mask, q, 0).r;
    if (id > 0.5 && abs(id - own) > 0.25) { s = max(s, 1.0 - f32(k) * 0.06); }
  }
  return s;
}
fn shade(px: vec2<f32>, own: f32) -> f32 {
  return shade_over(px, own, 0.16);
}

// the land beyond the summit: the far hills pale with distance, the nearer slopes and corries darker
fn far_land(w: vec2<f32>) -> f32 {
  let h = u.view.w;
  let far = h + 0.02 - 0.07 * fbm(vec2(w.x * 0.45 + 3.0, 1.0));
  let mid = h - 0.12 - 0.12 * fbm(vec2(w.x * 0.7 + 11.0, 2.0)) + 0.04 * sin(w.x * 1.1 + 0.6);
  let fog = u.weather.z;
  if (w.y > far) {
    // the sky: bright, a few slow clouds the long exposures blur
    let c = fbm(vec2<f32>(w.x * 0.35 - u.t.x * 0.012, w.y * 0.9));
    return 1.05 + 0.55 * smoothstep(0.3, 0.72, c) + 0.08 * (w.y - h);
  }
  var v: f32;
  if (w.y > mid) {
    let k = (far - w.y) / max(far - mid, 0.01);
    v = mix(1.18, 0.95, k) + 0.06 * fbm(w * vec2(4.0, 12.0));
  } else {
    // the nearer slopes: snow-streaked gullies, heather and scree darker
    let deep = clamp((mid - w.y) / 0.25, 0.0, 1.0);
    let gully = smoothstep(0.55, 0.7, fbm(vec2<f32>(w.x * 3.0 + w.y * 1.5, w.y * 6.0)));
    v = mix(0.86, 0.55, deep) - 0.14 * smoothstep(0.5, 0.75, fbm(w * vec2(2.5, 7.0)));
    v = mix(v, 1.15, gully * clamp(u.weather.x * 14.0 + 0.15, 0.0, 1.0));
  }
  // cloud on the hill: a veil, lighter and flatter, the far hills going first
  return mix(v, 1.02, fog * (0.3 + 0.25 * clamp((w.y - mid) / 0.3, 0.0, 1.0)));
}

// the summit's own ground, a plane going away from the camera: granite slabs and blocks, nearer ones larger,
// snow lying between them, drifted deeper in the cairn's lee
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
  var tone = mix(0.06, 0.4 + 0.22 * c.y, rim) * (0.85 + 0.25 * noise(p * 9.0));
  // lichen and moss: dark blotches; the blocks' tops lit, more so near
  tone *= 1.0 - 0.4 * smoothstep(0.6, 0.8, fbm(p * 3.0 + c.y * 7.0));
  tone *= (0.6 + 0.6 * max(u.sun.y, 0.1) + 0.25 * smoothstep(0.1, 0.4, c.x)) * cloud(w);
  let s = u.weather.x;
  if (s > 0.002) {
    let lee = 1.0 + 1.4 * smoothstep(0.0, -1.0, w.x) * smoothstep(-3.2, -1.2, w.x);
    // the tallest blocks stand out of it, their tops blown clear
    let tall = smoothstep(0.68, 0.8, c.y) * smoothstep(0.05, 0.2, c.x);
    let cover = s * lee * 12.0 - 0.75 * tall - rim * c.y * 0.15 + 0.3 * fbm(p * 0.7) - 0.2;
    let white = smoothstep(0.0, 0.1, cover);
    // the snow wind-carved into ridges across the wind, each lit on its sunward side
    let sg = vec2<f32>(g.x * 2.2 + 0.4 * fbm(g * 0.8), g.y * 7.0);
    let ridge = noise(vec2<f32>(sg.x * 0.6 + sg.y * 0.15, sg.y)) - 0.5;
    let snowlit = 0.84 + 0.22 * ridge + 0.08 * noise(p * 3.0);
    tone = mix(tone, snowlit * (0.8 + 0.25 * cloud(w)), white);
  }
  return tone * (1.0 - 0.5 * shade_over(px, -9.0, 0.9 + 1.4 * (1.0 - u.sun.y)));
}

@fragment fn fs_back(i: VO) -> @location(0) vec4<f32> {
  let w = world_of(i.pos.xy);
  var e = 0.0;
  if (w.y > ground(w.x)) {
    e = far_land(w);
  } else {
    e = summit(w, i.pos.xy);
  }
  // inside the cairn: the dark between its stones
  let top = core_top(w.x);
  if (abs(w.x) < 0.98 && w.y < top && w.y > ground(w.x) - 0.05) {
    // small stones deep in shadow between the big ones
    let k = smoothstep(top - 0.03, top - 0.12, w.y);
    let rub = cells2(w * 26.0);
    let small = smoothstep(0.02, 0.1, rub.y - rub.x) * (0.03 + 0.07 * rub.z);
    e = mix(e, 0.015 + small, k);
  }
  return vec4<f32>(e, e, e, 1.0);
}

// rime's feathers along a stone's windward side, level with the wind: long and short needles, each its own
// length (w: the world point)
fn needles(q: vec2<f32>, seed: f32) -> f32 {
  let n = noise(vec2<f32>(q.y * 70.0 + seed * 50.0, seed * 9.0));
  let m = noise(vec2<f32>(q.y * 210.0 + seed * 20.0, 3.0));
  return 0.25 + 0.75 * n * n + 0.25 * m;
}

@fragment fn fs_stone(i: SO) -> @location(0) vec4<f32> {
  let s = st.s[i.k];
  let o = outline(s, i.w);
  let d = o.d;
  let fw = o.fw;
  let q = o.q;
  let r = s.a.w;
  let px = 1.0 / u.view.z;
  if (d > px) {
    // rime: feathers of ice grown out into the wind from the windward faces, in freezing fog
    let far = u.weather.y * needles(i.w, s.b.y) * smoothstep(0.15, 0.7, o.fw.x);
    if (d > far || far < px) { discard; }
    let k = smoothstep(far, far * 0.3, d);
    let ice = 0.95 * (1.0 - 0.35 * shade(i.pos.xy, f32(i.k) + 1.0));
    return vec4<f32>(ice * k, ice * k, ice * k, k);
  }
  let depth = max(-d, 0.0);
  let grain = q * 55.0 + s.b.y * 91.0;
  let dark = shade(i.pos.xy, f32(i.k) + 1.0);
  // a block of Cairngorm granite, weathered round as the plateau's blocks are: its face turned its own way,
  // rounding over toward its outline, knobbled where the crystals stand proud, a crack or two
  let turn = vec2<f32>(fract(s.b.y * 13.7) - 0.5, fract(s.b.y * 29.3) - 0.5) * 0.7;
  let round = 1.0 - clamp(depth / (r * 0.6), 0.0, 1.0);
  let bump = vec2<f32>(fbm(q * 11.0 + s.b.y * 40.0), fbm(q * 11.0 + s.b.y * 40.0 + 5.3)) - 0.5;
  let knob = vec2<f32>(noise(grain * 0.5) - 0.5, noise(grain * 0.5 + 7.0) - 0.5);
  let nrm = normalize(vec3<f32>(fw * (1.7 * round * round + 0.1) + turn + 0.7 * bump + 0.15 * knob, 1.0));
  let bevel = 1.0 - round;
  let crack = cells2(q * 4.0 + s.b.y * 23.0);
  // granite, coarse: pink feldspar (dark to the silver), grey quartz, a speck of mica
  var alb = 0.26 + 0.24 * fract(s.b.y * 7.31) + 0.06 * (fbm(q * 9.0 + s.b.y * 30.0) - 0.5);
  alb += 0.07 * smoothstep(0.6, 0.85, noise(grain * 1.4)) - 0.08 * smoothstep(0.82, 0.95, noise(grain * 2.9 + 4.0));
  // lichen with the years: grey crust pale, the map lichen's yellow dark, ringed black
  let age = s.b.z;
  if (age > 6.0) {
    let grow = clamp((age - 6.0) / 60.0, 0.0, 1.0);
    let lc = cells(q * 46.0 + s.b.y * 13.0);
    let size = 0.15 + 0.3 * grow;
    let on = step(lc.y, 0.12 + 0.4 * grow);
    let spot = smoothstep(size, size - 0.08, lc.x) * on;
    let map = lc.y < 0.05 + 0.12 * grow;
    let crust = select(0.66, 0.2, map);
    let ring = smoothstep(0.03, 0.0, abs(lc.x - size + 0.03)) * on * select(0.0, 1.0, map);
    alb = mix(alb, crust, spot * 0.55);
    alb = mix(alb, 0.08, ring * 0.4);
  }
  let lit = max(dot(nrm, normalize(u.sun.xyz)), 0.0) * (1.0 - 0.85 * dark) * cloud(i.w);
  let sky = 0.1 + 0.5 * max(nrm.y, 0.0) + 0.12 * nrm.z;
  var e = alb * (sky + 1.1 * lit * u.sun.w);
  e *= 1.0 - 0.5 * smoothstep(0.05, 0.0, crack.y - crack.x) * step(0.7, crack.z);
  // where it meets what it rests on, and its underside
  e *= mix(1.0, 0.3 + 0.7 * smoothstep(0.0, 0.03, depth), smoothstep(0.2, -0.4, fw.y));
  e *= 1.0 - 0.5 * max(-fw.y, 0.0) * (1.0 - bevel);
  // snow lying along its upper faces, rime grown on its windward ones
  let wind = 0.6 + 0.4 * noise(vec2<f32>(q.x * 30.0, q.y * 30.0) + s.b.y * 40.0);
  let snow = u.weather.x * smoothstep(0.45, 0.85, fw.y) * wind;
  if (snow > 0.002) {
    let k = smoothstep(snow, snow * 0.45, depth);
    e = mix(e, (1.12 + 0.1 * fw.y) * (1.0 - 0.45 * dark) * mix(0.82, 1.0, k), k);
  }
  let feather = 0.5 + 0.5 * noise(vec2<f32>(q.y * 160.0, q.x * 12.0 + s.b.y * 50.0));
  let rime = min(u.weather.y, 0.02) * smoothstep(0.2, 0.8, fw.x) * feather;
  if (rime > 0.002) {
    e = mix(e, 1.02 * (1.0 - 0.3 * dark), smoothstep(rime, rime * 0.4, depth) * 0.85);
  }
  e *= 1.0 + 0.35 * s.b.w;
  let a = clamp(-d / px + 0.5, 0.0, 1.0);
  return vec4<f32>(e * a, e * a, e * a, a);
}
