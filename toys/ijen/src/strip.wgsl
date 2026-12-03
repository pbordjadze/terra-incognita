// The strip under the brush (toy-kit field.rs prelude): the India ink of the night, dried in blooms
// with a brush smeared through them, thinner where the gas and the fire's light are, the turquoise
// dye of the lake, the lemon of set sulfur. Written as density (absorbance to red, green, blue, over DMAX).
// p0: the drawing's number, pixels a point, the wind (cells/s), the drawing's flash (0 none, 1 madder, 2 clear, 3 violet).
// The grid: r set sulfur, g gas, b the fire's light, a how fresh the set sulfur is.

const DMAX: f32 = 6.0;

fn rim(u: f32) -> f32 { return 0.165 + 0.03 * sin(u * 7.0 + 1.0) + 0.015 * sin(u * 17.0); }
fn shore(u: f32) -> f32 { return 0.80 + 0.022 * sin(u * 5.0 + 0.4) + 0.009 * sin(u * 13.0); }

// The dye drying on a strip treated first: it pools into blooms that dry with a darker tide-line at their
// edge, laid afresh on every drawing so the paint boils from image to image. Returns how near a tide-line
// (1 at it) and the bloom's own depth (0..1).
fn blooms(px: vec2<f32>, size: f32, d: f32) -> vec2<f32> {
  let q = px / size + vec2<f32>(d * 7.31, d * 3.17);
  let warp = vec2<f32>(noise2(q * 0.5 + vec2<f32>(1.7, d * 0.9)), noise2(q * 0.5 + vec2<f32>(d * 1.1, 4.3))) - 0.5;
  let m = noise2(q + warp * 1.4) * 0.7 + noise2(q * 2.3 + vec2<f32>(3.1, d * 1.7)) * 0.3;
  let tide = 1.0 - smoothstep(0.0, 0.03, abs(m - 0.5));
  return vec2<f32>(tide, m);
}

// A brush's smear: long streaks of thicker and thinner paint along the stroke, its angle new each drawing.
fn smear(px: vec2<f32>, k: f32, d: f32, ang: f32) -> f32 {
  let along = vec2<f32>(sin(ang), cos(ang));
  let across = vec2<f32>(-along.y, along.x);
  return noise2(vec2<f32>(dot(px, across) / (3.5 * k), dot(px, along) / (80.0 * k)) + vec2<f32>(d * 5.3, d * 2.9));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let d = u.p0.x;
  let k = u.p0.y;
  let uu = px.x / u.size.x;
  let v = px.y / u.size.y;
  let f = fld(vec2<f32>(uu * u.grid.x, v * u.grid.y));
  let light = f.b;
  let r0 = rim(uu);
  let s0 = shore(uu);
  // a hand's wobble in each region's edge, new each drawing
  let wob = (noise2(vec2<f32>(px.x / (14.0 * k), d)) - 0.5) * 3.0 * k / u.size.y;
  var dens: vec3<f32>;
  var cs = 38.0 * k;
  if (v < r0 + wob) {
    // the night sky over the rim: thin ink, deep indigo
    dens = vec3<f32>(2.35, 2.45, 1.45) + vec3<f32>(0.3, 0.3, 0.4) * (1.0 - v / r0);
    cs = 55.0 * k;
  } else if (v > s0 + wob) {
    // the acid lake: turquoise dye under the night's ink, streaked level by its ripples
    let rip = noise2(vec2<f32>(px.x / (60.0 * k), px.y / (3.0 * k) + d * 0.3));
    let rip2 = noise2(vec2<f32>(px.x / (25.0 * k) + d * 0.7, px.y / (1.6 * k)));
    dens = vec3<f32>(3.3, 1.25, 1.05) - vec3<f32>(0.6, 0.55, 0.45) * smoothstep(0.55, 0.85, rip) + vec3<f32>(0.5, 0.4, 0.3) * smoothstep(0.6, 0.9, rip2);
    dens = dens - vec3<f32>(0.3, 0.35, 0.3) * (1.0 - smoothstep(0.0, 0.05, v - s0)) + vec3<f32>(0.4) * smoothstep(0.05, 0.2, v - s0);
    cs = 34.0 * k;
  } else {
    // the rock: dense ink, its ribs a little thinner, the wall under the rim densest
    let rib = noise2(vec2<f32>(px.x / (26.0 * k), px.y / (70.0 * k)));
    let wall = 1.0 - smoothstep(r0, r0 + 0.14, v);
    dens = vec3<f32>(2.35, 2.7, 1.95) - vec3<f32>(0.55, 0.5, 0.35) * rib + vec3<f32>(0.6) * wall;
    // the rim's edge, drawn in a heavier line
    if (v - r0 < 2.2 * k / u.size.y) { dens = dens + vec3<f32>(1.4); }
  }
  // the dye's blooms, a brush's smears through them, and the fine grain of the dried paint
  let c = blooms(px, cs, d);
  let ang = (hash2(vec2<f32>(d, 3.0)) - 0.5) * 1.1;
  let sm = smear(px, k, d, ang);
  let fine = noise2(px / (5.0 * k) + vec2<f32>(d * 3.7, d * 1.3));
  dens = dens * (0.88 + 0.16 * c.x + 0.28 * (c.y - 0.5) + 0.22 * (sm - 0.5) + 0.1 * fine);
  // a dye run into some of the blooms as they dried: violet, a madder red, a dark green; which, and where,
  // new each drawing
  let pick = noise2(px / (140.0 * k) + vec2<f32>(d * 0.73, d * 0.41));
  let bloom = smoothstep(0.45, 0.8, c.y);
  if (pick < 0.38) { dens = dens + vec3<f32>(-0.45, 0.3, -0.5) * bloom; }
  else if (pick > 0.64) { dens = dens + vec3<f32>(-0.5, 0.25, 0.25) * bloom; }
  else if (pick > 0.56) { dens = dens + vec3<f32>(0.4, -0.2, 0.3) * bloom; }
  // set sulfur: lemon dye, an ochre ink settling into it as it ages
  let edge = (noise2(px / (5.0 * k) + vec2<f32>(d, -d)) - 0.5) * 0.2;
  let sulfur = smoothstep(0.06, 0.4, f.r + edge);
  if (v > r0 && v < s0) {
    let lemon = vec3<f32>(0.1, 0.28, 2.4) * (0.85 + 0.3 * c.x + 0.2 * (sm - 0.5));
    let old = vec3<f32>(0.35, 0.45, 0.2);
    dens = mix(dens, lemon + old * (1.0 - f.a) * (1.0 - 0.6 * light), sulfur);
  }
  // the fire's light on what is near it: the ink thinned toward blue
  dens = dens - vec3<f32>(0.45, 0.95, 1.7) * min(light * 0.9, 0.9) * (1.0 - 0.5 * sulfur);
  // the gas: a grey-violet wash, lit blue near the fire
  // the wash laid on in long strokes the way the gas goes, thicker and thinner along them
  let wind = u.p0.z;
  let along = normalize(vec2<f32>(wind * 0.5, -6.0));
  let across = vec2<f32>(-along.y, along.x);
  let fib = noise2(vec2<f32>(dot(px, across) / (9.0 * k), dot(px, along) / (70.0 * k)) + vec2<f32>(d * 0.13, 0.0));
  let g = (1.0 - exp(-f.g * 2.2)) * (0.55 + 0.7 * fib);
  let haze = vec3<f32>(1.45, 1.35, 1.0) - vec3<f32>(0.35, 0.55, 0.75) * min(light, 1.0);
  dens = mix(dens, haze, g * 0.8);
  // the sulfur smoke that has drifted up over the rim, in long slow wisps going with the wind
  let drift = vec2<f32>(px.x / (150.0 * k) - d * 0.012 * (wind + 2.0), px.y / (34.0 * k) + d * 0.004);
  let wisp = smoothstep(0.48, 0.78, noise2(drift + vec2<f32>(0.0, noise2(drift * 0.5) * 1.5)));
  let up = 1.0 - smoothstep(0.12, 0.42, v);
  dens = mix(dens, vec3<f32>(1.6, 1.5, 1.25), wisp * up * 0.45);
  // now and then a frame flashes: flooded with madder, wiped nearly clear, or drowned in violet
  let flash = u.p0.w;
  if (flash > 0.5 && flash < 1.5) { dens = dens * 0.75 + vec3<f32>(0.1, 0.9, 0.7); }
  else if (flash > 1.5 && flash < 2.5) { dens = dens * 0.45; }
  else if (flash > 2.5) { dens = mix(dens, vec3<f32>(1.3, 2.2, 0.35), 0.45); }
  dens = max(dens, vec3<f32>(0.0));
  return vec4<f32>(dens / DMAX, 1.0);
}
