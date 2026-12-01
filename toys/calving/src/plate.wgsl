// The plate: everything the sets didn't carry, as Zeman's studio made it. The sky and the far shore are a
// painted glass, ruled as an engraver ruled a sky (parallel lines, heavier where it is darker, broken white
// where the clouds are); the water is "stock footage" printed through a lined filter, so the sea's light and
// dark (its depth, the churn a roll leaves, the plume) come out only as horizontal lines, thicker or thinner;
// the rock is cross-hatched. No grey here is a grey: every tone is the share of a line's pitch that is ink.
//
// u.p0: waterline (px), the film frame, the horizon (px), px a point.  u.p1: the plate's weave (px), the
// wave's drawn height (×), the glacier front's x (m).  The field: r churn, g plume, b the surface's height (m), a the bed (km).

const PAPER = vec3<f32>(0.93, 0.915, 0.885);
const INK = vec3<f32>(0.07, 0.065, 0.06);
const MX0 = -60.0;
const MCELL = 11.0;
const MZ = 13.0;

fn hash1(x: f32) -> f32 { return fract(sin(x * 127.1) * 43758.5453); }

fn fbm(p: vec2<f32>) -> f32 {
  var s = 0.0; var a = 0.5; var q = p;
  for (var i = 0; i < 4; i = i + 1) { s = s + a * noise2(q); q = q * 2.03 + vec2<f32>(1.7, 9.2); a = a * 0.5; }
  return s;
}

// A family of ruled lines along `coord` (px), `gap` px apart, each `tone` of the pitch wide: the ink there.
fn ruled(coord: f32, gap: f32, tone: f32) -> f32 {
  let hw = 0.5 * clamp(tone, 0.0, 1.0) * gap;
  let f = fract(coord / gap);
  let d = min(f, 1.0 - f) * gap;
  if (hw < 0.5) {
    // a line thinner than a pixel prints as a fainter pixel, as a fine line does
    return hw * 2.0 * (1.0 - smoothstep(0.0, 1.0, d));
  }
  return 1.0 - smoothstep(hw - 0.5, hw + 0.5, d);
}

fn col(x: f32) -> f32 { return (x - MX0) / MCELL; }
fn surface_m(x: f32) -> f32 { return fld(vec2<f32>(col(x), 0.5)).b; }
fn bed_m(x: f32) -> f32 { return fld(vec2<f32>(col(x), 0.5)).a * 1000.0; }

fn sky(px: vec2<f32>, horizon: f32, pt: f32) -> f32 {
  let gap = 1.55 * pt;
  let v = clamp(px.y / horizon, 0.0, 1.0);
  var tone = mix(0.6, 0.16, smoothstep(0.0, 1.0, v));
  // clouds: white masses with their undersides shaded, long and low as over the ice sheet
  let q = vec2<f32>(px.x / (300.0 * pt), px.y / (85.0 * pt));
  let n = fbm(q + vec2<f32>(u.time * 0.004, 0.0));
  let n_below = fbm(q + vec2<f32>(u.time * 0.004, 0.18));
  let c = smoothstep(0.47, 0.53, n) * smoothstep(0.98, 0.3, v);
  // a cloud's underside: where the cloud thins going down, the lines thicken (its shadowed belly)
  let c_below = smoothstep(0.47, 0.53, n_below);
  let under = clamp(c - c_below, 0.0, 1.0);
  tone = mix(tone, 0.05, c) + under * 0.3;
  // the low sun's glare, off to the left behind cloud
  let sun = vec2<f32>(u.size.x * 0.24, horizon * 0.78);
  let g = length((px - sun) / vec2<f32>(1.0, 0.7)) / (90.0 * pt);
  tone = tone * smoothstep(0.15, 1.3, g);
  // each ruled line wavers a hair (the ruling machine's lines are straight; the glass painter's are not quite)
  let wav = 0.25 * pt * sin(px.x / (37.0 * pt) + floor(px.y / gap) * 1.7);
  return ruled(px.y + wav, gap, tone);
}

// The far side of the fjord: the rim of the ice sheet's land, low and rounded, hatched along its fall lines
// (the engraver's lines run down a slope), heavier on the slopes turned from the sun, with snowfields left white.
fn ridge(x: f32, pt: f32) -> f32 {
  let q = x / pt;
  return (16.0 + 34.0 * fbm(vec2<f32>(q * 0.0045, 3.1)) + 10.0 * noise2(vec2<f32>(q * 0.018, 7.7))) * pt;
}

fn shore(px: vec2<f32>, horizon: f32, pt: f32) -> vec2<f32> {
  let r = ridge(px.x, pt);
  let top = horizon - r;
  if (px.y < top - 1.5 * pt) { return vec2<f32>(0.0, 0.0); }
  let slope = (ridge(px.x + 6.0 * pt, pt) - ridge(px.x - 6.0 * pt, pt)) / (12.0 * pt);
  // lit where the slope faces left, toward the low sun
  let lit = clamp(0.5 + slope * 2.5, 0.0, 1.0);
  let down = clamp((px.y - top) / max(r, 1.0), 0.0, 1.0);
  let snow = smoothstep(0.56, 0.62, fbm(vec2<f32>(px.x / (22.0 * pt), px.y / (9.0 * pt)))) * (1.0 - down * 0.6);
  var tone = mix(0.62, 0.16, lit) * (0.75 + 0.35 * down) * (1.0 - snow * 0.9);
  // the lines lean with the slope (a shear, so neighbouring lines stay parallel)
  let coord = px.x + (px.y - top) * clamp(slope, -1.2, 1.2) * 0.9;
  var ink = ruled(coord, 1.45 * pt, tone);
  if (tone > 0.45) { ink = max(ink, ruled(px.y, 1.45 * pt, tone - 0.35)); }
  // the ridge's contour, cut firm
  let edge = 1.0 - smoothstep(0.0, 1.1 * pt, abs(px.y - top));
  return vec2<f32>(1.0, max(ink, edge * 0.9));
}

// Bergs far down the fjord standing on the horizon: flat tops, a lit face and a ruled shadow side.
fn far_bergs(px: vec2<f32>, horizon: f32, pt: f32) -> vec2<f32> {
  var out = vec2<f32>(0.0, 0.0);
  for (var i = 0; i < 4; i = i + 1) {
    let fi = f32(i);
    let cx = u.size.x * (0.08 + 0.21 * fi + 0.05 * hash1(fi + 3.0));
    let w = (16.0 + 22.0 * hash1(fi + 9.0)) * pt;
    let h = (5.0 + 8.0 * hash1(fi + 17.0)) * pt;
    let d = (px.x - cx) / w;
    let top = horizon - h * (1.0 - 0.25 * d * d);
    if (abs(d) < 1.0 && px.y > top && px.y < horizon + 0.5 * pt) {
      let lit = smoothstep(0.1, -0.1, d - 0.25);
      let tone = mix(0.55, 0.08, lit);
      var ink = ruled(px.x, 1.3 * pt, tone);
      let e = 1.0 - smoothstep(0.0, 1.0 * pt, px.y - top);
      out = vec2<f32>(1.0, max(ink, e));
    }
  }
  return out;
}

// The glacier's front going away across the fjord, painted on the glass: the cut front in the section is
// its near end; its face recedes toward the vanishing point on the horizon, fluted and ruled, the ice
// sheet's surface above it running back white to the sky. A vertical face, so its lines are vertical.
fn far_front(px: vec2<f32>, horizon: f32, wl: f32, pt: f32) -> vec2<f32> {
  let fx = (u.p1.w - u.center.x) * u.scale + u.size.x * 0.5;
  let vp = vec2<f32>(u.size.x * 0.42, horizon);
  let cliff = 72.0 * u.scale;
  if (px.x <= vp.x || px.y <= horizon || px.y >= wl || fx <= vp.x + 4.0) { return vec2<f32>(0.0); }
  // where the ray from the vanishing point through this pixel meets the near end (the section's front)
  let k = min((px.x - vp.x) / (fx - vp.x), 1.0);
  var y_near = horizon + (px.y - horizon) / max(k, 1e-3);
  if (px.x >= fx) { y_near = min(y_near, wl - cliff - 1.0); }
  if (y_near > wl) { return vec2<f32>(0.0); }
  if (y_near >= wl - cliff) {
    // the face: flutes ruled down it, closing up with distance; darker toward its foot, a notch of shadow
    // at the waterline
    let down = (y_near - (wl - cliff)) / cliff;
    let col = (y_near - horizon) * 0.0 + px.x;
    let gap = max(1.1 * pt, 2.6 * pt * k);
    let flute = 0.5 + 0.5 * sin((px.x - vp.x) / max(k, 0.05) * 0.21);
    var ink = ruled(col, gap, 0.18 + 0.25 * down + 0.2 * flute);
    let foot = 1.0 - smoothstep(0.0, 1.2 * pt, wl - y_near - 2.0);
    ink = max(ink, foot * 0.9);
    // the face's top edge, cut firm
    let edge = 1.0 - smoothstep(0.0, 0.9 * pt, abs(y_near - (wl - cliff)) * k);
    return vec2<f32>(1.0, max(ink, edge));
  }
  // the ice sheet's surface beyond: white, crossed by the crevasse fields' dark ticks, ruled toward the sky
  let z = 1.0 / max((px.y - horizon) / max(wl - cliff - horizon, 1.0), 0.02);
  let lane = z * 2.0;
  let cell = vec2<f32>((px.x - vp.x) * z / (5.0 * pt), lane);
  let ci = floor(cell);
  // a crevasse: a short dark slot across the flow, closing up with distance
  let f = fract(cell);
  let slot = step(0.8, hash2(ci)) * (1.0 - smoothstep(0.0, 0.12, abs(f.y - 0.5))) * step(0.15, f.x) * step(f.x, 0.85);
  // the surface ruled faint and level, as the engravers ruled snowfields
  let lines = ruled(px.y, 1.5 * pt, 0.1);
  return vec2<f32>(1.0, max(slot * 0.85, lines));
}

// Two great bergs out in the mélange, painted on the glass as Riou drew his: towering, pinnacled, lit on
// the sun's side and ruled close on the other.
fn great_bergs(px: vec2<f32>, horizon: f32, wl: f32, pt: f32) -> vec2<f32> {
  var out = vec2<f32>(0.0);
  for (var i = 0; i < 2; i = i + 1) {
    let fi = f32(i);
    let v = 0.22 + 0.2 * fi;
    let base = horizon + (wl - horizon) * v;
    let cx = u.size.x * (0.14 + 0.2 * fi);
    let w = (34.0 + 18.0 * fi) * pt * (0.6 + v);
    let h = (70.0 + 22.0 * fi) * pt * (0.6 + v);
    let d = (px.x - cx) / w;
    if (abs(d) < 1.0 && px.y < base && px.y > base - h) {
      // a broken, pinnacled profile: a tall spire, a lower one leaning off it, a ragged table between
      let p1 = pow(max(0.0, 1.0 - abs(d + 0.3 - 0.1 * fi) / 0.5), 1.25);
      let p2 = 0.68 * pow(max(0.0, 1.0 - abs(d - 0.38) / 0.4), 1.5);
      let table = 0.36 * smoothstep(0.92, 0.7, abs(d) * 1.0);
      let jag = 0.05 * (fbm(vec2<f32>(d * 14.0, fi * 3.0)) - 0.5);
      let top = base - h * (max(max(p1, p2), table) + jag);
      if (px.y > top) {
        let lit = smoothstep(0.08, -0.08, d + 0.1 - 0.35 * (px.y - top) / h);
        var ink = ruled(px.x - px.y * 0.3, 1.4 * pt, mix(0.62, 0.06, lit));
        let e = 1.0 - smoothstep(0.0, 1.1 * pt, px.y - top);
        let foot = 1.0 - smoothstep(0.0, 1.5 * pt, base - px.y);
        out = vec2<f32>(1.0, max(max(ink, e), foot * 0.8));
      }
    }
  }
  return out;
}

// The fjord's surface beyond the cut, going away to the horizon: ruled waves closing up with distance, the
// mélange's floes thick toward the glacier.
fn fjord_surface(px0: vec2<f32>, horizon: f32, near: f32, pt: f32, eta: f32) -> f32 {
  // the swell running down the fjord lifts the brash across its whole breadth, the near rows the most
  let v0 = clamp((px0.y - horizon) / max(near - horizon, 1.0), 0.0, 1.0);
  let px = vec2<f32>(px0.x, px0.y + eta * u.scale * v0 * 0.9);
  let v = clamp((px.y - horizon) / max(near - horizon, 1.0), 0.0, 1.0);
  let z = 1.0 / (v + 0.05);
  let lane = z * 9.0;
  let x = (px.x - u.size.x * 0.5) / (pt * 40.0) * z;
  // floes, as cells on the water: a cell is a floe where its hash says, more toward the glacier
  let g = vec2<f32>(x * 1.6, lane * 0.55);
  let gi = floor(g);
  var best = 9.0; var second = 9.0; var id = vec2<f32>(0.0);
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let c = gi + vec2<f32>(f32(i), f32(j));
      let o = vec2<f32>(hash2(c), hash2(c + 7.3));
      let d = length(g - c - o);
      if (d < best) { second = best; best = d; id = c; } else if (d < second) { second = d; }
    }
  }
  let toward = px.x / u.size.x;
  let floe = hash2(id + 1.1) < 0.25 + 0.5 * toward;
  let edge = second - best;
  // the swell's face toward the eye is in shadow, its back catches the light
  var tone = 0.38 + 0.12 * v + clamp(-eta * 0.02, -0.15, 0.2);
  let wav = sin(x * 3.0 + lane * 0.7 + u.time * 1.3) * 0.12;
  var ink = ruled(lane + wav, 1.0, tone);
  if (floe) {
    // a floe: paper, with a dark line along its near (lower) edge
    let lower = edge < 0.08 && (g.y - id.y - hash2(id + 7.3)) > 0.0;
    ink = select(0.0, 0.9, lower);
  }
  return ink;
}

fn water(px: vec2<f32>, world: vec2<f32>, pt: f32) -> f32 {
  let depth = world.y;
  let cell = vec2<f32>(col(world.x), max(depth, 0.0) / MZ);
  let f = fld(cell);
  let churn = f.r;
  var tone = 0.24 + 0.26 * smoothstep(0.0, 750.0, depth);
  // light through the surface, in shafts
  let shaft = pow(max(0.0, sin((world.x + depth * 0.45) * 0.035 + 2.0 * fbm(vec2<f32>(world.x * 0.004, u.time * 0.05)))), 6.0);
  tone = tone - 0.16 * shaft * (1.0 - smoothstep(0.0, 380.0, depth));
  // the plume: fresh water rising up the face, paler, with its bubbles
  tone = tone - f.g * 0.22;
  let gap = 1.8 * pt;
  // the filter's lines are straight; the footage behind them breaks them where the water moves
  let brk = fbm(vec2<f32>(px.x / (9.0 * pt), floor(px.y / gap) * 0.37 + u.p0.y * 0.11));
  // the churn: the filter's ruled lines themselves bent and thickened where the water is stirred, as
  // footage of churning water shows through a lined filter; they lie straight again as it settles
  let t = u.time;
  let q = world / vec2<f32>(90.0, 40.0) + vec2<f32>(0.11 * t, -0.17 * t);
  let bend = (fbm(q) - 0.5) * 2.0 * min(churn, 1.2) * 9.0 * pt;
  let line_tone = tone * (0.8 + 0.4 * brk) + 0.18 * min(churn, 1.0);
  var ink = ruled(px.y + bend, gap, line_tone);
  if (f.g > 0.2) {
    let b = vec2<f32>(world.x / 6.0, (depth + u.time * 40.0) / 6.0);
    let bi = floor(b);
    let o = vec2<f32>(hash2(bi), hash2(bi + 3.7)) * 0.6 + 0.2;
    let r = length(b - bi - o) * 6.0 * u.scale;
    let ring = (1.0 - smoothstep(0.0, 0.7 * pt, abs(r - 1.4 * pt))) * step(0.6, hash2(bi + 9.1)) * f.g;
    let hole = 1.0 - smoothstep(1.0 * pt, 1.4 * pt, r);
    ink = mix(ink, 0.0, hole * step(0.6, hash2(bi + 9.1)) * f.g);
    ink = max(ink, ring * 0.8);
  }
  return ink;
}

// The rock under the fjord: bedded strata cut as wavering horizontal lines over a light diagonal tint, the
// moraine's boulders outlined along the bed.
fn rock(px: vec2<f32>, world: vec2<f32>, bed: f32, pt: f32) -> f32 {
  let below = world.y + bed;
  let gap = 1.5 * pt;
  // the bedrock: gneiss, cut in close crossed hatching, darker than any water, in beds that dip and break
  let dip = world.y + 40.0 * fbm(vec2<f32>(world.x / 220.0, 2.0)) - world.x * 0.12;
  let bedno = floor(dip / 46.0);
  let shade = 0.42 + 0.22 * hash1(bedno * 3.1);
  var ink = ruled((px.x + px.y) * 0.7071 + bedno * 2.0, gap, shade);
  ink = max(ink, ruled((px.x - px.y) * 0.7071, gap, shade - 0.18));
  // the joints between beds: white seams with a dark lip
  let seam = abs(fract(dip / 46.0) - 0.02) * 46.0 * u.scale;
  ink = mix(ink, 0.0, 1.0 - smoothstep(0.6 * pt, 1.2 * pt, seam));
  // the moraine on top: a pale band of rubble, stones outlined
  if (below < 38.0) {
    ink = ruled(px.y, 1.6 * pt, 0.12);
    let g = world / 18.0;
    let gi = floor(g);
    let o = vec2<f32>(hash2(gi), hash2(gi + 5.5)) * 0.5 + 0.25;
    let d = (g - gi - o) * vec2<f32>(1.0, 1.5);
    let r = length(d);
    let size = 0.22 + 0.2 * hash2(gi + 2.2);
    if (r < size) {
      ink = select(ruled((px.x - px.y) * 0.7071, 1.2 * pt, 0.35 * step(0.0, d.y)), 0.9, r > size - 0.07);
    }
  }
  return ink;
}

fn backdrop(px0: vec2<f32>, world0: vec2<f32>) -> vec4<f32> {
  let pt = u.p0.w;
  let px = px0 - u.p1.xy;
  let world = world0 - u.p1.xy / u.scale;
  let wl = u.p0.x;
  let horizon = u.p0.z;
  let eta = surface_m(world.x) * u.p1.z;
  let surf = wl - eta * u.scale;
  var ink = 0.0;
  if (px.y < surf) {
    if (px.y < horizon) {
      ink = sky(px, horizon, pt);
      let s = shore(px, horizon, pt);
      if (s.x > 0.0) { ink = s.y; }
      let b = far_bergs(px, horizon, pt);
      if (b.x > 0.0) { ink = b.y; }
    } else {
      ink = fjord_surface(px, horizon, wl, pt, eta);
      let b = far_bergs(px, horizon, pt);
      if (b.x > 0.0) { ink = b.y; }
      let g = great_bergs(px, horizon, wl, pt);
      if (g.x > 0.0) { ink = g.y; }
      let f = far_front(px, horizon, wl, pt);
      if (f.x > 0.0) { ink = f.y; }
    }
    // the horizon, ruled firm
    ink = max(ink, 0.85 * (1.0 - smoothstep(0.0, 0.9 * pt, abs(px.y - horizon))));
  } else {
    let bed = bed_m(world.x);
    if (world.y > -bed) {
      ink = rock(px, world, bed, pt);
      let edge = 1.0 - smoothstep(0.0, 1.4 * pt, abs((world.y + bed) * u.scale));
      ink = max(ink, edge);
    } else {
      ink = water(px, world, pt);
    }
  }
  // the cut's waterline: a firm line, and short ruled crests riding on it
  let dl = px.y - surf;
  ink = max(ink, 1.0 - smoothstep(0.7 * pt, 1.4 * pt, abs(dl)));
  let crest = abs(dl + 2.2 * pt + 1.2 * pt * sin(px.x / (5.0 * pt) + u.time * 3.0));
  ink = max(ink, (1.0 - smoothstep(0.2 * pt, 0.7 * pt, crest)) * step(0.0, sin(px.x / (11.0 * pt) + u.time)) * 0.8);
  let c = mix(PAPER, INK, clamp(ink, 0.0, 1.0));
  return vec4<f32>(c, 1.0);
}
