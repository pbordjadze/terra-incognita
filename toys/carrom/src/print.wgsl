// The press: the plates (`tex`, two sets side by side: A = yellow, red, blue; B = black, pink, buff) printed one
// ink after another onto cheap label paper, as a Sivakasi offset press printed a matchbox or firework label.
// What comes from the process, not a filter:
//   the plates: each ink is its own plate, so each is laid down out of place on the sheet (registration):
//     a cheap job's fixed slip of this press, a point or so for each colour (two between some) (the paper shows where a
//     colour misses its neighbour, and a colour runs past its key line), and a new small slip on every
//     sheet fed (p0.x, the sheet); the black key, laid first and set by, slips least
//   the inks: flat spot inks, each solid where its plate is: no halftone screen (the labels of the litho
//     presses were printed so, a few colours each its own plate, no tints)
//   the ink: transparent inks over each other (a red over a yellow is an orange, over the buff a red-brown), the
//     black nearly opaque; each ink's film a little uneven, new each sheet
//   the paper: an off-white, unbleached stock with its fibres
// p0: the sheet, pixels a point, plate pixels a point, 1 for Reduce Motion (the sheet held still)
// p1: one plate set's width and height (px), the gutter between the sets (px), unused

fn cover(t: f32) -> f32 {
  // a spot ink prints solid or not at all: the plate's edge (its soft pixel) is where the ink stops, a little
  // spread into the paper
  return smoothstep(0.32, 0.68, clamp(t, 0.0, 1.0));
}

fn plate(uv: vec2<f32>) -> vec4<f32> {
  return textureSampleLevel(tex, samp, uv, 0.0);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let sheet = u.p0.x;
  let ppp = max(u.p0.y, 0.5);
  let k = max(u.p0.z, 0.1);
  let still = u.p0.w;
  let pw = max(u.p1.x, 1.0);
  let ph = max(u.p1.y, 1.0);
  let gut = u.p1.z;
  let full = vec2<f32>(pw * 2.0 + gut, ph);
  let pt = px / ppp;

  // each plate's slip (points): the press's own, and this sheet's
  let base = array<vec2<f32>, 6>(
    vec2<f32>(-0.6, 0.3), vec2<f32>(1.3, -0.8), vec2<f32>(-1.0, 1.1), vec2<f32>(0.1, 0.15), vec2<f32>(-0.9, -1.0),
    vec2<f32>(0.8, 0.6));
  var slip: array<vec2<f32>, 6>;
  for (var i = 0; i < 6; i = i + 1) {
    let fi = f32(i);
    let j = vec2<f32>(hash2(vec2<f32>(sheet, fi * 3.1 + 0.5)), hash2(vec2<f32>(fi * 7.7 + 1.3, sheet))) - 0.5;
    slip[i] = base[i] + j * 0.7 * (1.0 - still);
  }

  let a_r = plate((pt + slip[1]) * k / full);
  let a_y = plate((pt + slip[0]) * k / full);
  let a_b = plate((pt + slip[2]) * k / full);
  let off = vec2<f32>(pw + gut, 0.0);
  let b_k = plate(((pt + slip[3]) * k + off) / full);
  let b_p = plate(((pt + slip[4]) * k + off) / full);
  let b_f = plate(((pt + slip[5]) * k + off) / full);
  let tints = array<f32, 6>(a_y.x, a_r.y, a_b.z, b_k.x, b_p.y, b_f.z);

  // the paper
  let sd = select(sheet, 3.0, still > 0.5);
  let fib = noise2(pt * vec2<f32>(0.9, 0.12) + vec2<f32>(sd * 0.0, 0.0)) * 0.6 + noise2(pt * 2.3) * 0.4;
  let uvs = px / u.size;
  let age = length((uvs - 0.5) * vec2<f32>(1.0, 0.8));
  var col = vec3<f32>(0.945, 0.915, 0.83) * (0.975 + 0.035 * fib) - vec3<f32>(0.0, 0.015, 0.05) * age * age;

  let inks = array<vec3<f32>, 6>(
    vec3<f32>(0.99, 0.84, 0.12),   // chrome yellow
    vec3<f32>(0.93, 0.19, 0.13),   // vermilion
    vec3<f32>(0.07, 0.33, 0.70),   // blue
    vec3<f32>(0.10, 0.09, 0.11),   // black
    vec3<f32>(0.96, 0.28, 0.60),   // pink
    vec3<f32>(0.91, 0.72, 0.47));  // buff, a spot ink: the plywood, the skin
  for (var i = 0; i < 6; i = i + 1) {
    let fi = f32(i);
    let c = cover(tints[i]);
    // the ink film, a little uneven, new each sheet
    let film = 0.9 + 0.1 * noise2(pt * 0.11 + vec2<f32>(fi * 13.0 + sd * 1.7, sd * 0.9));
    col = col * mix(vec3<f32>(1.0, 1.0, 1.0), inks[i], c * film);
  }
  return vec4<f32>(col, 1.0);
}
