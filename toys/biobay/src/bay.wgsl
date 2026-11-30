// Mosquito Bay on Oskar Fischinger's Lumigraph (skin.rs): a rubber skin in a dark room, lit only by four
// beams that skim it from slits along its edges, each through a colour wheel that lays its beam in thin
// layers of different colours just off the skin. Nothing shows but what stands forward into the beams:
// here, the skin pushed out by the bay's light. A bump catches each beam on the side that faces its slit,
// in the colour of the layer it stands in, unless a nearer bump has the beam first; the paint's fine
// crystals glint where the light falls. With the moon up, the house lights come up and the beams wash out.
// A field (toy-kit field.rs), two grids side by side: (height cm, reached from left, right, top) and
// (reached from bottom, the bay's light, -, -).
// u.p0 = (the moon 0..1, CELL cm, the water's width cm, the grid's width in cells);
// u.p1 = the four wheels' positions, in filters (left, right, top, bottom).

// Where the beams lie off the skin (cm): the lowest layer's foot, and each layer's depth. Four layers.
const FOOT = 0.22;
const LAYER = 0.42;
const LAYERS = 4.0;
// The room: black velvet behind; with the house lights up, the rubber shows, a dull grey.
const VELVET = vec3<f32>(0.004, 0.004, 0.007);
const RUBBER = vec3<f32>(0.13, 0.12, 0.14);

// The four filters on every wheel (Fischinger's wheels held four colours): a deep blue, a cyan, a violet,
// a sea green; the bay's own blue the first of them.
fn filter_of(i: f32) -> vec3<f32> {
  let k = i32(i - 4.0 * floor(i / 4.0));
  if (k == 0) { return vec3<f32>(0.05, 0.28, 1.0); }
  if (k == 1) { return vec3<f32>(0.10, 0.85, 1.0); }
  if (k == 2) { return vec3<f32>(0.55, 0.22, 1.0); }
  return vec3<f32>(0.25, 1.0, 0.55);
}

// The colour a slit's beam has at height `z` off the skin: the layer it falls in, through its wheel at
// `wheel`, the layers' edges a little soft (the slit is not a knife edge), and nothing past the last.
fn beam(z: f32, wheel: f32, slit: f32) -> vec3<f32> {
  let k = (z - FOOT) / LAYER;
  if (k < -0.3 || k > LAYERS + 0.3) { return vec3<f32>(0.0); }
  let inside = smoothstep(-0.3, 0.15, k) * (1.0 - smoothstep(LAYERS - 0.15, LAYERS + 0.3, k));
  let layer = clamp(floor(k), 0.0, LAYERS - 1.0);
  let f = layer + slit + wheel;
  let edge = smoothstep(0.82, 1.0, fract(k));
  let a = mix(filter_of(floor(f)), filter_of(floor(f) + 1.0), fract(f));
  let b = mix(filter_of(floor(f) + 1.0), filter_of(floor(f) + 2.0), fract(f));
  // the lower layers are the brighter: the slit's lamp is nearer them
  return mix(a, b, edge) * inside * (1.15 - 0.12 * layer);
}

fn left(c: vec2<f32>) -> vec4<f32> {
  return fld(vec2<f32>(clamp(c.x, 0.5, u.p0.w - 0.5), clamp(c.y, 0.5, u.grid.y - 0.5)));
}
fn right(c: vec2<f32>) -> vec4<f32> {
  return fld(vec2<f32>(clamp(c.x, 0.5, u.p0.w - 0.5) + u.p0.w, clamp(c.y, 0.5, u.grid.y - 0.5)));
}

// The crystals in the skin's paint: fixed to the rubber, each glints when the beam finds it.
fn crystals(world: vec2<f32>, t: f32) -> f32 {
  let s = 0.22;
  let g = world / s;
  let c = floor(g);
  let sp = vec2<f32>(hash2(c + 3.1), hash2(c + 7.7)) * 0.7 + 0.15;
  let d = length(fract(g) - sp) * s;
  let r = 0.03 + 0.03 * hash2(c + 9.9);
  let tw = 0.5 + 0.5 * sin(t * (6.0 + 9.0 * hash2(c + 5.5)) + hash2(c) * 30.0);
  return step(0.86, hash2(c + 2.2)) * exp(-d * d / (r * r)) * tw;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let moon = u.p0.x;
  let cs = u.p0.y;
  let c = world / cs + 0.5;
  let a = left(c);
  let b = right(c);
  let z = a.x;
  // the skin's slope (cm a cm), from the cells around
  let gx = (left(c + vec2<f32>(1.0, 0.0)).x - left(c - vec2<f32>(1.0, 0.0)).x) / (2.0 * cs);
  let gy = (left(c + vec2<f32>(0.0, 1.0)).x - left(c - vec2<f32>(0.0, 1.0)).x) / (2.0 * cs);
  // how squarely the skin here faces each slit (the beam comes in nearly flat, so a little tilt is a lot)
  let face = vec4<f32>(gx, -gx, gy, -gy) * 3.2;
  let reached = vec4<f32>(a.y, a.z, a.w, b.x);
  // each lamp's beam spreads from its slit, so is brighter near its own edge
  let wh = u.size / u.scale;
  let near = vec4<f32>(world.x, wh.x - world.x, world.y, wh.y - world.y);
  let d = near / (0.45 * wh.x);
  let fall = 1.0 / (1.0 + d * d);

  var col = vec3<f32>(0.0);
  for (var i = 0; i < 4; i = i + 1) {
    let k = smoothstep(0.0, 1.0, clamp(face[i], 0.0, 1.6)) * reached[i] * fall[i] * 2.1;
    col = col + beam(z, u.p1[i], f32(i)) * k;
  }
  // the crystals, where any beam falls
  let lum = dot(col, vec3<f32>(0.3, 0.5, 0.2));
  col = col + vec3<f32>(0.85, 0.95, 1.0) * crystals(world, u.time) * smoothstep(0.05, 0.5, lum) * 1.4;

  // the room: black, until the moon brings the house lights up and the beams wash out on the grey rubber
  // the house lights hang above the skin: the rubber shows its bumps lit from the top, shadowed below
  let house = RUBBER * clamp(0.9 - gy * 2.5 + 0.25 * smoothstep(0.0, 1.5, z), 0.3, 1.8);
  let room = mix(VELVET, house, moon);
  col = room + col * mix(1.0, 0.14, moon);
  // the frame that hides the lamps, at the edges of the screen, a hair lighter than the velvet
  let e = min(min(px.x, u.size.x - px.x), min(px.y, u.size.y - px.y)) / u.scale;
  col = col + vec3<f32>(0.012, 0.011, 0.016) * (1.0 - smoothstep(0.0, 0.6, e)) * (1.0 - moon);
  return vec4<f32>(col / (1.0 + col * 0.12), 1.0);
}
