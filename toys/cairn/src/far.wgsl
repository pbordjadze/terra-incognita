// What lies beyond the summit's own snow, looking north-west from the cairn (after scene.wgsl, before
// light.wgsl): the sky, the summit's broad dome to the left, and on the
// right the lip where the summit falls away into the north corries, with Glenmore far below: its pine forest
// dark, Loch Morlich pale in it, the hills north of the glen and the lowlands of Strathspey to the horizon.
// The depths beyond the lip are drawn shallower than their true angles (the glen lies 945 m down and 6.5 km
// off, 8° under the horizon, which the cairn would hide), so that a glimpse of it shows past the cairn.

// the sky as the blue-sensitive negative takes it: so bright that it is nearly the paper's own white, its
// clouds faint in it (carried right and away on the westerly), heavier and greyer on a day of cloud on the
// hill, when snow hangs from them
fn sky(w: vec2<f32>) -> f32 {
  let h = u.view.w;
  let a = max(w.y - h, 0.0);
  let dist = 1.0 / (a + 0.1);
  let drift = u.more.y;
  let cp = vec2<f32>(w.x * dist * 1.7 - drift * 1.7, dist * 3.2 - drift * 1.2);
  let warp = vec2<f32>(fbm(cp * 0.6 + 4.0), fbm(cp * 0.6 + 9.0)) - 0.5;
  let c = fbm(cp * 0.8 + warp * 1.4);
  let heavy = u.weather.z;
  let cover = 0.6 - 0.2 * heavy - 0.1 * u.weather.w;
  let mass = smoothstep(cover - 0.06, cover + 0.1, c);
  let body = fbm(cp * 2.1 + 1.7 + warp);
  let tone = 0.8 + 0.25 * body - 0.2 * heavy;
  var e = mix(1.3 - 0.06 * clamp(a / 3.0, 0.0, 1.0), tone, mass * (0.55 + 0.3 * heavy));
  let veil = smoothstep(0.45, 0.75, fbm(vec2<f32>((w.x - 0.3 * a) * 1.4 - drift * 2.0, a * 0.4)));
  e = mix(e, 0.9, u.weather.w * veil * 0.5);
  return e;
}

// where the summit's own ground ends, seen from the cairn: to the left its broad dome, going on past the
// weather station (out of the picture, off to the left); to the right its lip, where it falls into the north corries (m)
fn brow(x: f32) -> f32 {
  let k = smoothstep(-0.3, 0.6, x);
  return u.view.w - mix(0.1, 0.42, k) - 0.015 * fbm(vec2<f32>(x * 0.7 + 1.0, 5.0));
}

// the hills north of the glen (the Kincardine hills, Meall a' Bhuachaille the highest, off to the right):
// their tops, rounded (m)
fn sq(v: f32) -> f32 {
  return v * v;
}
fn hills_top(x: f32) -> f32 {
  return u.view.w - 0.075 + 0.035 * exp(-sq((x - 1.8) / 0.7)) + 0.01 * sin(x * 3.1 + 0.6) + 0.008 * fbm(vec2<f32>(x * 4.0, 2.0));
}
// where the glen's forest gives way to the hills' open slopes
fn forest_top(x: f32) -> f32 {
  return u.view.w - 0.15 + 0.014 * fbm(vec2<f32>(x * 9.0, 7.0)) + 0.025 * exp(-sq((x - 1.8) / 0.5));
}
// the corrie's two sides, falling from the lip toward the glen, between them a V that the glen shows in:
// their tops (m)
fn corrie_sides(x: f32) -> f32 {
  let v = brow(x) + 0.06 + 0.55 * abs(x - 0.95) + 0.012 * sin(x * 9.0);
  return min(v, u.view.w - 0.07);
}

// Loch Morlich: how far a point is inside it, 0..1 (its middle at 328°, beyond the cairn's right shoulder;
// it lies east to west, so it shows long and thin, its east end's beach to the right)
fn loch(w: vec2<f32>) -> f32 {
  let c = vec2<f32>(0.95, u.view.w - 0.205);
  let p = (w - c) / vec2<f32>(0.3, 0.024);
  let r = length(p) + 0.1 * (fbm(vec2<f32>(w.x * 10.0, 3.0)) - 0.5);
  return smoothstep(1.0, 0.95, r);
}

// the far land beyond the summit (above the brow): the lowlands to the horizon, the hills north of the glen,
// the forest of Glenmore with Loch Morlich in it, and the corrie's snowy sides falling to it from the lip,
// their rock ribs dark, the one facing the sun lit
fn far_land(w: vec2<f32>) -> f32 {
  let h = u.view.w;
  let x = w.x;
  // (the horizon: the Moray lowlands and the sea's haze, a little under the eye)
  let skyline = h - 0.004 + 0.003 * fbm(vec2<f32>(x * 2.0, 0.5));
  if (w.y > skyline) {
    return sky(w);
  }
  let a = h - w.y;
  // the lowlands of Strathspey and beyond: flat, pale with the distance, a field or wood darker here and there
  var v = 1.06 - 0.14 * smoothstep(0.45, 0.7, fbm(vec2<f32>(x * 5.0, a * 140.0))) - 1.0 * a;
  let top = hills_top(x);
  if (w.y < top) {
    // the hills: snow on their tops and in their hollows, the heather dark below; the side toward the sun
    // (left) lit
    let slope = (hills_top(x + 0.01) - hills_top(x - 0.01)) / 0.02;
    let snow = smoothstep(0.035, 0.0, top - w.y) * smoothstep(0.35, 0.6, fbm(vec2<f32>(x * 14.0, w.y * 90.0)) + 0.2);
    var hill = mix(0.4 + 0.14 * fbm(vec2<f32>(x * 20.0, w.y * 160.0)), 1.0, snow);
    hill *= 1.0 - 0.35 * smoothstep(0.0, 0.25, slope);
    v = mix(hill, 1.05, 0.25);
  }
  if (w.y < forest_top(x)) {
    // Glenmore's pines: dark, a stipple of their crowns, their snowy rides and clearings pale
    let tree = cells(vec2<f32>(x * 220.0, w.y * 260.0));
    let crowns = 0.08 + 0.16 * smoothstep(0.1, 0.5, tree.x) + 0.08 * tree.y;
    let clear = smoothstep(0.63, 0.7, fbm(vec2<f32>(x * 6.0, w.y * 40.0)));
    v = mix(mix(crowns, 0.8, clear), 1.0, 0.2);
    // the loch, frozen and snowed over or holding the sky's light, either way bright, a little streaked by
    // the wind; the beach at its east end paler still
    let l = loch(w);
    let streak = noise(vec2<f32>(x * 30.0, w.y * 600.0));
    v = mix(v, 1.1 + 0.06 * streak + 0.1 * smoothstep(0.1, 0.3, x - 0.95), l);
  }
  // the corrie's sides, falling from the lip into the glen: snow ribbed with dark rock running down the fall
  // line; the far side faces the low sun (lit), the near one turns from it (grey)
  let sides = corrie_sides(x);
  if (w.y < sides && x > -0.3) {
    let fall = select(-1.0, 1.0, x > 0.95);
    let rib = fbm(vec2<f32>((x - 0.95) * 26.0 - fall * (w.y - brow(x)) * 14.0, w.y * 6.0));
    let rock = smoothstep(0.57, 0.66, rib) * smoothstep(0.0, 0.015, sides - w.y);
    let lit = select(0.78, 1.04, x > 0.95);
    v = mix(lit + 0.05 * fbm(vec2<f32>(x * 9.0, w.y * 60.0)), 0.14, rock);
    // (the crest of each side catching the sun)
    v += 0.08 * smoothstep(0.006, 0.0, sides - w.y);
  }
  // cloud on the hill: banks of it carried across on the wind, and a veil over all on a day in cloud
  let fog = u.weather.z;
  let bank = smoothstep(0.5, 0.78, fbm(vec2<f32>(x * 1.1 - u.more.y * 2.4, w.y * 7.0 + 2.0)));
  return mix(v, 1.1, fog * (0.08 + 0.6 * bank));
}
