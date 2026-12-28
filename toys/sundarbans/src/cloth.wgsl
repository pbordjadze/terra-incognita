// The scroll itself (toy-kit backdrop.rs prelude, with the painted layer as `tex`): coarse cotton sized
// with tamarind and wood-apple and coated with chalk, the weave still showing through; the bands the
// patua rules between panels in chalk-and-size, with lines and small circles; the pigments laid on it
// thin, sinking into the weave, the soot black densest; and the evening's gold over everything.
// p0: the current panel's top (px), the scroll's pitch from panel to panel (px), a panel's height (px),
//     the panels' left edge (px).
// p1: their right edge (px), the evening's gold (0..1), the brush's scale, the time.

const INK = vec3<f32>(0.085, 0.07, 0.065);
const CHALK = vec3<f32>(0.95, 0.91, 0.82);
const VERMILION = vec3<f32>(0.80, 0.21, 0.11);
const INDIGO = vec3<f32>(0.17, 0.22, 0.46);
const TURMERIC = vec3<f32>(0.93, 0.70, 0.15);

// Threads of the cotton, warp and weft, a little uneven (slubs), as a lift of the chalk over each.
fn weave(px: vec2<f32>, k: f32) -> f32 {
  let p = px / (2.6 * k);
  let warp = 0.5 + 0.5 * sin(p.x * 3.14159 + noise2(vec2<f32>(p.x * 0.05, p.y * 0.8)) * 2.0);
  let weft = 0.5 + 0.5 * sin(p.y * 3.14159 + noise2(vec2<f32>(p.x * 0.8, p.y * 0.05)) * 2.0);
  let over = select(weft, warp, (i32(floor(p.x)) + i32(floor(p.y))) % 2 == 0);
  let slub = noise2(vec2<f32>(p.x * 0.07, floor(p.y) * 0.9)) * noise2(vec2<f32>(floor(p.x) * 0.9, p.y * 0.07));
  return over * 0.7 + slub * 0.6;
}

// The bands between panels: two black rules at each side, a vermilion stripe and a row of small circles
// inside them, the middle left plain for the figures painted there.
fn band(px: vec2<f32>, by: f32, bh: f32, x0: f32, x1: f32, k: f32) -> vec4<f32> {
  let v = by / bh;
  let e = min(v, 1.0 - v) * bh;
  var c = vec4<f32>(0.0);
  if (e < 3.0 * k) { c = vec4<f32>(INK, 1.0); }
  else if (e > 6.0 * k && e < 13.0 * k) { c = vec4<f32>(VERMILION, 1.0); }
  else if (e > 16.0 * k && e < 30.0 * k) {
    let gap = 22.0 * k;
    let cx = (floor((px.x - x0) / gap) + 0.5) * gap + x0;
    let cy = select(by, bh - by, v > 0.5);
    let d = length(vec2<f32>(px.x - cx, cy - 23.0 * k));
    if (d < 6.5 * k) {
      if (d > 4.6 * k) { c = vec4<f32>(INK, 1.0); } else { c = vec4<f32>(select(INDIGO, TURMERIC, (i32(floor((px.x - x0) / gap)) % 2) == 0), 1.0); }
    }
  } else if (e > 32.0 * k && e < 34.0 * k) { c = vec4<f32>(INK, 1.0); }
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p1.z;
  let top = u.p0.x;
  let pitch = u.p0.y;
  let ph = u.p0.z;
  let x0 = u.p0.w;
  let x1 = u.p1.x;
  let gold = u.p1.y;
  let paint = textureSampleLevel(tex, samp, px / u.size, 0.0);
  let wv = weave(px, k);
  // the chalk ground, its size patchy
  let sizing = noise2(px / (140.0 * k)) * 0.6 + noise2(px / (37.0 * k)) * 0.4;
  var ground = CHALK * (0.95 + 0.05 * sizing) + vec3<f32>(0.0, -0.01, -0.04) * sizing;
  ground = ground * (1.0 - 0.05 * wv);
  var col = ground;
  // the ruled bands and the side margins
  let ly = px.y - top;
  let lm = ly - floor(ly / pitch) * pitch;
  var deco = vec4<f32>(0.0);
  if (lm > ph) { deco = band(px, lm - ph, pitch - ph, x0, x1, k); }
  let m = min(px.x - x0, x1 - px.x);
  if (m < 0.0) {
    let e = -m;
    if (e > 3.0 * k && e < 5.5 * k) { deco = vec4<f32>(INK, 1.0); }
    if (e > 8.0 * k && e < 14.0 * k) { deco = vec4<f32>(VERMILION, 1.0); }
    if (e > 16.5 * k && e < 18.5 * k) { deco = vec4<f32>(INK, 1.0); }
  }
  // the painted layer over the bands, then everything sunk into the weave
  let a = paint.a + deco.a * (1.0 - paint.a);
  var pig = deco.rgb * deco.a * (1.0 - paint.a) + paint.rgb;
  if (a > 0.001) { pig = pig / a; }
  let dark = 1.0 - max(max(pig.r, pig.g), pig.b);
  let gran = noise2(px / (2.2 * k)) - 0.5;
  // thin pigment rides the threads' tops less; soot sits dense
  let cover = a * clamp(0.86 + 0.14 * dark + 0.1 * (1.0 - wv) + gran * 0.12, 0.0, 1.0);
  col = mix(ground, pig * (0.97 + 0.06 * gran), cover);
  // the gum's fine cracks in thick paint
  let crack = step(0.985, noise2(px / (5.0 * k)) * noise2(px.yx / (6.0 * k) + vec2<f32>(3.0, 1.0)) * 4.0);
  col = mix(col, col * 0.82, crack * a * 0.5);
  // the evening: gold light over the cloth
  col = col * mix(vec3<f32>(1.0), vec3<f32>(1.06, 0.90, 0.60), gold) + vec3<f32>(0.05, 0.03, 0.0) * gold;
  // the scroll rolled at the top and bottom of the view
  let ry = min(px.y, u.size.y - px.y) / u.size.y;
  col = col * (0.86 + 0.14 * smoothstep(0.0, 0.035, ry));
  return vec4<f32>(col, 1.0);
}
