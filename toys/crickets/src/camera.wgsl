// The camera and the print: the set and its cel shot on three-strip Technicolor (a prism behind the lens
// splits the light onto three black-and-white negatives, red, green and blue) and printed by dye transfer,
// a matrix for each record soaking up its dye (cyan, magenta, yellow) and pressed in turn onto the blank:
// the dyes' densities add, a little impure, and a matrix laid a hair off its register fringes the edges.
// Then the gate's weave, the lamps' flicker and the print's dust.
// p0: the frame (24 a second), the drawing, pixels a point, motion (0 with Reduce Motion).
// p1: the reel's registration error (x, y in pixels), the exposure.

fn dens(x: f32) -> f32 { return -log(max(x, 0.002)) / 2.302585; }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let f = u.p0.x;
  let k = u.p0.z;
  let m = u.p0.w;
  let weave = vec2<f32>(hash2(vec2<f32>(f, 1.0)) - 0.5, hash2(vec2<f32>(f, 2.0)) - 0.5) * vec2<f32>(0.8, 1.2) * k * m;
  let reg = u.p1.xy * k;
  let uv = (px + weave) / u.size;
  // each record from its own negative, the matrices a hair apart
  let r = textureSampleLevel(tex, samp, uv + reg / u.size, 0.0).r;
  let g = textureSampleLevel(tex, samp, uv, 0.0).g;
  let b = textureSampleLevel(tex, samp, uv - reg / u.size, 0.0).b;
  // the dyes: cyan takes red, magenta green, yellow blue, each a little of its neighbours (impure dyes)
  let dc = dens(r);
  let dm = dens(g);
  let dy = dens(b);
  let dr = dc + 0.08 * dm;
  let dg = dm + 0.10 * dc + 0.06 * dy;
  let db = dy + 0.14 * dm;
  // the print's contrast and its black: dye transfer's blacks were deep, its highlights clean
  let gamma = 1.08;
  var c = pow(vec3<f32>(10.0), -vec3<f32>(dr, dg, db) * gamma) * u.p1.z;
  // the lamps' flicker, frame to frame
  c = c * (1.0 + (hash2(vec2<f32>(f, 7.0)) - 0.5) * 0.025 * m);
  // the negatives' grain (the print, being dye, has none of its own)
  let gr = hash2(floor(px / (1.4 * k)) + vec2<f32>(f * 1.7, f * 0.9)) - 0.5;
  c = c * (1.0 + gr * 0.05);
  // dust on the print: a speck now and then, never two frames running
  let cell = floor(px / (90.0 * k));
  let h = hash2(cell + vec2<f32>(f * 0.37, f * 0.11));
  if (h > 0.9965 && m > 0.5) {
    let o = (vec2<f32>(hash2(cell + f), hash2(cell - f)) + cell) * 90.0 * k;
    if (length(px - o) < (0.7 + 1.4 * hash2(cell * 1.3 + f)) * k) { c = c * 0.35 + vec3<f32>(0.05); }
  }
  // the lens's fall-off to the corners
  let v = (px / u.size - 0.5) * vec2<f32>(1.0, 0.8);
  c = c * (1.0 - dot(v, v) * 0.45);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
