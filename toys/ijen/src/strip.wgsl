// The strip under the brush (toy-kit field.rs prelude): the India ink of the night, dried into the cells
// the chemicals on the strip leave it in, thinner where the gas and the fire's light are, the turquoise
// dye of the lake, the lemon of set sulfur. Written as density (absorbance to red, green, blue, over DMAX).
// p0: the drawing's number, pixels a point, the wind (cells/s), unused.
// The grid: r set sulfur, g gas, b the fire's light, a how fresh the set sulfur is.

const DMAX: f32 = 6.0;

fn rim(u: f32) -> f32 { return 0.165 + 0.03 * sin(u * 7.0 + 1.0) + 0.015 * sin(u * 17.0); }
fn shore(u: f32) -> f32 { return 0.80 + 0.022 * sin(u * 5.0 + 0.4) + 0.009 * sin(u * 13.0); }

// The ink drying on a strip treated first: it pulls into cells and piles at their edges, as a drop dries
// to a ring. Returns how near an edge (1 at it) and the cell's own random.
fn cells(px: vec2<f32>, size: f32, d: f32) -> vec2<f32> {
  // the strip's chemicals don't lie evenly: the cells are pulled and stretched
  let q = px / size;
  let warp = vec2<f32>(noise2(q * 0.35 + vec2<f32>(d * 1.3, 0.0)), noise2(q * 0.35 + vec2<f32>(5.2, d * 0.7))) - 0.5;
  let p = q + warp * 1.6 + vec2<f32>(d * 7.31, d * 3.17);
  let i = floor(p);
  var f1 = 9.0;
  var f2 = 9.0;
  var id = 0.0;
  for (var y = -1; y <= 1; y = y + 1) {
    for (var x = -1; x <= 1; x = x + 1) {
      let c = i + vec2<f32>(f32(x), f32(y));
      let o = c + vec2<f32>(hash2(c), hash2(c + 17.0)) * 0.9;
      let r = length(p - o);
      if (r < f1) { f2 = f1; f1 = r; id = hash2(c + 3.0); } else if (r < f2) { f2 = r; }
    }
  }
  return vec2<f32>((1.0 - smoothstep(0.0, 0.1, f2 - f1)) * (0.4 + 0.6 * hash2(i + 11.0)), id);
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
  var cs = 30.0 * k;
  if (v < r0 + wob) {
    // the night sky over the rim: thin ink, deep indigo
    dens = vec3<f32>(2.35, 2.45, 1.45) + vec3<f32>(0.3, 0.3, 0.4) * (1.0 - v / r0);
    cs = 44.0 * k;
  } else if (v > s0 + wob) {
    // the acid lake: turquoise dye under the night's ink, streaked level by its ripples
    let rip = noise2(vec2<f32>(px.x / (60.0 * k), px.y / (3.0 * k) + d * 0.3));
    dens = vec3<f32>(3.3, 1.25, 1.05) - vec3<f32>(0.4, 0.4, 0.35) * smoothstep(0.55, 0.9, rip);
    dens = dens - vec3<f32>(0.3, 0.35, 0.3) * (1.0 - smoothstep(0.0, 0.05, v - s0)) + vec3<f32>(0.4) * smoothstep(0.05, 0.2, v - s0);
    cs = 22.0 * k;
  } else {
    // the rock: dense ink, its ribs a little thinner, the wall under the rim densest
    let rib = noise2(vec2<f32>(px.x / (26.0 * k), px.y / (70.0 * k)));
    let wall = 1.0 - smoothstep(r0, r0 + 0.14, v);
    dens = vec3<f32>(2.35, 2.7, 1.95) - vec3<f32>(0.55, 0.5, 0.35) * rib + vec3<f32>(0.6) * wall;
    // the rim's edge, drawn in a heavier line
    if (v - r0 < 2.2 * k / u.size.y) { dens = dens + vec3<f32>(1.4); }
  }
  // the ink's cells
  let c = cells(px, cs, d);
  // and the finer grain of the dried ink inside each cell
  let fine = noise2(px / (6.0 * k) + vec2<f32>(d * 3.7, c.y * 50.0));
  dens = dens * (0.9 + 0.18 * c.x + 0.1 * fine + 0.1 * (c.y - 0.5));
  // a dye run into some of the cells as they dried: violet, a madder red, a dark green
  let pick = hash2(vec2<f32>(c.y * 91.0, d));
  let bloom = smoothstep(0.35, 0.75, noise2(px / (90.0 * k) + vec2<f32>(d * 0.21, 0.0)));
  if (pick < 0.3) { dens = dens + vec3<f32>(-0.3, 0.2, -0.4) * bloom; }
  else if (pick < 0.45) { dens = dens + vec3<f32>(-0.4, 0.2, 0.2) * bloom; }
  // set sulfur: lemon dye, an ochre ink settling into it as it ages
  let edge = (noise2(px / (5.0 * k) + vec2<f32>(d, -d)) - 0.5) * 0.2;
  let sulfur = smoothstep(0.1, 0.55, f.r + edge);
  if (v > r0 && v < s0) {
    let lemon = vec3<f32>(0.1, 0.28, 2.4) * (0.85 + 0.3 * c.x);
    let old = vec3<f32>(0.35, 0.45, 0.2);
    dens = mix(dens, lemon + old * (1.0 - f.a) * (1.0 - 0.6 * light), sulfur);
  }
  // the fire's light on what is near it: the ink thinned toward blue
  dens = dens - vec3<f32>(0.45, 0.95, 1.7) * min(light * 1.4, 1.3) * (1.0 - 0.5 * sulfur);
  // the gas: a grey-violet wash, lit blue near the fire
  // the wash laid on in long strokes the way the gas goes, thicker and thinner along them
  let wind = u.p0.z;
  let along = normalize(vec2<f32>(wind * 0.5, -6.0));
  let across = vec2<f32>(-along.y, along.x);
  let fib = noise2(vec2<f32>(dot(px, across) / (9.0 * k), dot(px, along) / (70.0 * k)) + vec2<f32>(d * 0.13, 0.0));
  let g = (1.0 - exp(-f.g * 2.2)) * (0.55 + 0.7 * fib);
  let haze = vec3<f32>(1.45, 1.35, 1.0) - vec3<f32>(0.35, 0.55, 0.75) * min(light, 1.0);
  dens = mix(dens, haze, g * 0.8);
  dens = max(dens, vec3<f32>(0.0));
  return vec4<f32>(dens / DMAX, 1.0);
}
