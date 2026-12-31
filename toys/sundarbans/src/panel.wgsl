// One panel of the scroll, its ground painted flat as a patua paints it (toy-kit field.rs prelude):
// the water in indigo, lighter where shallow, with rows of little painted waves; the mud in the yellow
// clay gopimati, darker where the ebb has just left it wet; the forest floor green; every edge between
// them drawn in lamp-soot black. The breathing roots stand up out of the mud as short black strokes, and
// the tide covers them as it rises.
// p0: the grid's top left (px), pixels a cell, the water's level (m).
// p1: how fast the water falls (0..1) and rises (0..1), the brush's scale, the go's number.
// The grid: r the bed (m), g a shoal's sand (0..1), b how thick the roots stand (0..1).

const INK = vec3<f32>(0.085, 0.07, 0.065);
const CHALK = vec3<f32>(0.95, 0.91, 0.82);
const INDIGO = vec3<f32>(0.17, 0.22, 0.46);
const SKY = vec3<f32>(0.44, 0.60, 0.76);
const CLAY = vec3<f32>(0.76, 0.62, 0.38);
const WET = vec3<f32>(0.50, 0.40, 0.27);
const SAND = vec3<f32>(0.88, 0.80, 0.58);
const GREEN = vec3<f32>(0.30, 0.47, 0.24);
const DEEP = vec3<f32>(0.17, 0.31, 0.17);
const FOREST = 2.45;

fn bed_at(c: vec2<f32>) -> vec4<f32> {
  return fld(c);
}

// The breathing roots near a pixel: one stroke a small square of mud at most, its foot's bed and how
// much of it stands above the water decide whether it shows.
fn roots(px: vec2<f32>, o: vec2<f32>, cs: f32, level: f32, k: f32) -> f32 {
  let g = 7.0 * k;
  let cell = floor(px / g);
  let h = hash2(cell);
  let foot = vec2<f32>((cell.x + 0.2 + 0.6 * hash2(cell + vec2<f32>(3.1, 1.7))) * g, (cell.y + 0.9) * g);
  let f = bed_at((foot - o) / cs);
  if (h > f.z * f.z * 0.55) { return 0.0; }
  if (f.x > FOREST - 0.1 || f.x < level - 0.32) { return 0.0; }
  let above = clamp((f.x + 0.3 - level) / 0.3, 0.0, 1.0);
  let top = foot.y - 5.5 * k * above;
  let lean = (hash2(cell + vec2<f32>(9.0, 2.0)) - 0.5) * 1.5 * k;
  let x = foot.x + lean * (foot.y - px.y) / (5.5 * k);
  if (abs(px.x - x) < 0.75 * k && px.y > top && px.y < foot.y) { return 1.0; }
  return 0.0;
}

// Rows of little arcs, the patua's waves, drifting with the stream.
fn waves(px: vec2<f32>, k: f32, t: f32) -> f32 {
  let sz = vec2<f32>(15.0, 9.0) * k;
  let row = floor(px.y / sz.y);
  let q = vec2<f32>(px.x + t * 3.0 * k * (1.0 + hash2(vec2<f32>(row, 3.0))), px.y);
  let cell = floor(q / sz);
  if (hash2(cell) < 0.45) { return 0.0; }
  let f = fract(q / sz) * sz;
  let d = length(f - vec2<f32>(sz.x * 0.5, sz.y * 0.85)) - sz.x * 0.28;
  if (f.y > sz.y * 0.85) { return 0.0; }
  return 1.0 - smoothstep(0.6 * k, 1.3 * k, abs(d));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let o = u.p0.xy;
  let cs = u.p0.z;
  let level = u.p0.w;
  let k = u.p1.z;
  let c = (px - o) / cs;
  if (c.x < 0.0 || c.y < 0.0 || c.x > u.grid.x || c.y > u.grid.y) { return vec4<f32>(0.0); }
  // the hand's wander along every edge
  let wob = vec2<f32>(noise2(px / (19.0 * k)) - 0.5, noise2(px / (19.0 * k) + vec2<f32>(7.0, 3.0)) - 0.5) * 0.45;
  let cc = c + wob;
  let f = bed_at(cc);
  let e = 0.6;
  let gx = (bed_at(cc + vec2<f32>(e, 0.0)).x - bed_at(cc - vec2<f32>(e, 0.0)).x) / (2.0 * e);
  let gy = (bed_at(cc + vec2<f32>(0.0, e)).x - bed_at(cc - vec2<f32>(0.0, e)).x) / (2.0 * e);
  let g = max(length(vec2<f32>(gx, gy)), 0.06);
  // how far from the water's edge and the forest's (px; positive on the dry side)
  let dw = (f.x - level) / g * cs;
  let df = (f.x - FOREST) / g * cs;
  var col: vec3<f32>;
  if (dw < 0.0) {
    let depth = level - f.x;
    col = mix(SKY, INDIGO, smoothstep(0.25, 2.2, depth));
    let w = waves(px, k, u.time) * smoothstep(0.3, 1.2, depth);
    col = mix(col, mix(SKY, CHALK, 0.5), w * 0.8);
    // the flood's edge, a dotted white line of foam
    let foam = step(-6.0 * k, dw) * step(dw, -2.6 * k) * step(0.55, hash2(floor(px / (4.0 * k))));
    col = mix(col, CHALK, foam * u.p1.y);
  } else if (df < 0.0) {
    col = CLAY * (0.96 + 0.08 * noise2(px / (11.0 * k)));
    col = mix(col, SAND, f.y * 0.85);
    // just left by the ebb: wet, darker, with a glint
    let wet = 1.0 - smoothstep(0.0, 0.15 + 1.1 * u.p1.x, f.x - level);
    col = mix(col, WET, wet * 0.8);
    let glint = step(0.93, hash2(floor(px / (3.0 * k)))) * wet;
    col = mix(col, CHALK, glint * 0.7);
  } else {
    col = GREEN * (0.94 + 0.1 * noise2(px / (17.0 * k)));
    // the forest floor's own marks: small leaves dashed in deep green
    let lc = floor(px / (9.0 * k));
    let lf = fract(px / (9.0 * k)) - vec2<f32>(0.5);
    let leaf = step(0.6, hash2(lc)) * (1.0 - step(0.12, abs(lf.x + lf.y * 0.6)) ) * step(abs(lf.y), 0.3);
    col = mix(col, DEEP, leaf * 0.8);
  }
  // the black line along every edge
  let line_w = 1.4 * k * (0.8 + 0.4 * noise2(px / (31.0 * k)));
  let edge = max(1.0 - smoothstep(line_w, line_w + 0.9, abs(dw)), (1.0 - smoothstep(line_w * 0.8, line_w * 0.8 + 0.9, abs(df))) * step(0.0, dw));
  col = mix(col, INK, edge);
  col = mix(col, INK, roots(px, o, cs, level, k));
  return vec4<f32>(col, 1.0);
}
