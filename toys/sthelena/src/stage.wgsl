// The show, each frame: the painted cloth cranked past the opening (sampled at the scroll), its cotton
// and its slack, the pieces moved over it, the oil lamps of the footlights lighting it from below, and
// the proscenium's valance above.
@group(0) @binding(1) var cloth: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

const LAMP_GAP: f32 = 0.12;

fn lamp_x(i: f32, hc: f32, w: f32) -> f32 {
  let n = max(floor(w / (LAMP_GAP * hc)), 1.0);
  return (i + 0.5) * w / n;
}

// Each lamp's flicker: an oil flame's unsteady brightness, its own.
fn flame(i: f32, t: f32, flick: f32) -> f32 {
  let w = sin(t * (7.0 + i * 1.3) + i * 4.0) * sin(t * (2.3 + i * 0.7)) + 0.5 * sin(t * (13.0 + i * 2.1) + i);
  return 1.0 + flick * 0.13 * w;
}

// The footlights' light on the cloth at `px`: the hall's dim light, and each lamp's warm pool thrown up
// the cloth from below, brightest along its foot.
fn footlight(px: vec2<f32>, t: f32, flick: f32) -> vec3<f32> {
  let w = su.v[0].x;
  let yf = su.v[1].y;
  let hc = su.v[1].w;
  let up = max(yf - px.y, 0.0) / hc;
  var warm = 0.0;
  let n = max(floor(w / (LAMP_GAP * hc)), 1.0);
  for (var i = 0.0; i < n; i = i + 1.0) {
    let x = lamp_x(i, hc, w);
    // each lamp's pool: round where it is thrown on the cloth's foot, spreading and fading as it rises
    let q = vec2<f32>((px.x - x) / (hc * (0.05 + 0.09 * min(up, 0.6))), up / 0.24);
    warm = warm + 0.6 * exp(-dot(q, q)) * flame(i, t, flick);
  }
  warm = warm + 0.22 * exp(-up / 0.1) + 0.1 * exp(-up / 0.5);
  // the lamps' light is the yellow of an oil flame
  return vec3<f32>(0.78, 0.79, 0.82) + vec3<f32>(0.75, 0.42, 0.1) * warm;
}

// A side curtain of the proscenium, gathered to a tie and falling to the stage: (colour, coverage).
fn curtain(px: vec2<f32>, t: f32) -> vec4<f32> {
  let w = su.v[0].x;
  let h = su.v[0].y;
  let hc = su.v[1].w;
  let left = px.x < w * 0.5;
  let x = select(w - px.x, px.x, left);
  let yn = px.y / h;
  let tie = 0.6;
  let edge = w * mix(mix(0.13, 0.035, ss(0.04, tie, yn)), 0.075, ss(tie, 1.0, yn));
  if (x > edge + 2.0) {
    return vec4<f32>(0.0);
  }
  // the folds, crowded at the tie
  let u = x / max(edge, 1.0);
  let folds = 0.6 + 0.4 * sin(u * 6.2832 * 3.5 + 0.6 * sin(yn * 9.0));
  var c = vec3<f32>(0.5, 0.13, 0.12) * folds * (0.88 + 0.2 * bristle(px, vec2<f32>(0.05, 1.0), 40.0, 3.0));
  c = c * (0.55 + 0.5 * u) * (0.75 + 0.35 * ss(0.3, 1.0, yn));
  // the gold fringe down its edge, and the tasselled cord at the tie
  c = mix(c, vec3<f32>(0.82, 0.62, 0.3) * (0.75 + 0.25 * step(0.5, fract(px.y / 4.0))), ss(edge - hc * 0.006, edge - hc * 0.002, x));
  let cord = abs(yn - tie) * h < hc * 0.008 && x < edge + 1.0;
  let tassel = length(vec2<f32>((x - edge) / (hc * 0.012), (px.y - (tie * h + hc * 0.03)) / (hc * 0.03))) < 1.0;
  if (cord || tassel) {
    c = vec3<f32>(0.85, 0.66, 0.3) * (0.8 + 0.2 * sin(px.y));
  }
  let lamp = footlight(vec2<f32>(select(w * 0.04, w * 0.96, !left), px.y), t, 0.0);
  return vec4<f32>(c * lamp * 0.85, max(ss(edge + 1.5, edge - 0.5, x), select(0.0, 1.0, tassel)));
}

fn valance(px: vec2<f32>, t: f32) -> vec4<f32> {
  let yv = su.v[1].x;
  let hc = su.v[1].w;
  let span = hc * 0.21;
  let s = fract(px.x / span);
  // swags of crimson cloth, each hung from two points, with a gold fringe along the hem
  let hem = yv + hc * 0.022 * (1.0 - pow(abs(s * 2.0 - 1.0), 1.6));
  if (px.y > hem + hc * 0.012) {
    return vec4<f32>(0.0);
  }
  let folds = 0.72 + 0.28 * sin(s * 6.2832 * 3.0 + sin(px.y / (hc * 0.02)));
  var c = vec3<f32>(0.5, 0.14, 0.13) * folds * (0.9 + 0.2 * bristle(px, vec2<f32>(0.2, 1.0), 30.0, 3.0));
  let fringe = ss(hem - hc * 0.003, hem, px.y);
  let threads = 0.75 + 0.25 * step(0.5, fract(px.x / 4.0));
  c = mix(c, vec3<f32>(0.8, 0.62, 0.3) * threads, fringe);
  let edge = ss(hem + hc * 0.012 * hash2(vec2<f32>(floor(px.x / 3.0), 1.0)), hem, px.y);
  return vec4<f32>(c * 0.85, max(edge, 1.0 - fringe));
}

// The footlights' trough: a painted board, and on it the lamps' brass and glowing glass chimneys.
fn footboard(px: vec2<f32>, t: f32, flick: f32) -> vec4<f32> {
  let w = su.v[0].x;
  let yf = su.v[1].y;
  let hc = su.v[1].w;
  var c = vec4<f32>(0.0);
  if (px.y > yf) {
    let grain = bristle(px, vec2<f32>(1.0, 0.0), 40.0, 2.0);
    var wood = vec3<f32>(0.33, 0.21, 0.14) * (0.85 + 0.3 * grain);
    wood = mix(wood, vec3<f32>(0.55, 0.4, 0.24), ss(yf + hc * 0.008, yf, px.y));
    c = vec4<f32>(wood * (1.0 + 0.15 * exp(-(px.y - yf) / (hc * 0.02))), 1.0);
  }
  let n = max(floor(w / (LAMP_GAP * hc)), 1.0);
  let i = clamp(floor(px.x / (w / n)), 0.0, n - 1.0);
  let x = lamp_x(i, hc, w);
  // painted with a small brush, as the cloth is: the outlines a little uneven, the strokes showing
  let jit = (vec2<f32>(noise2(px * 0.09), noise2(px * 0.09 + 5.0)) - 0.5) * 0.0016;
  let q = vec2<f32>((px.x - x) / hc, (px.y - yf) / hc) + jit;
  let hair = bristle(px, vec2<f32>(0.1, 1.0), 9.0, 1.4);
  // the brass font and the chimney's swell
  let font = abs(q.x) < 0.017 - q.y * 0.2 && q.y > -0.004 && q.y < 0.016;
  let sw = (q.y + 0.017) / 0.008;
  let r = 0.0085 + 0.004 * exp(-sw * sw);
  let glass = abs(q.x) < r && q.y > -0.045 && q.y <= -0.004;
  if (font) {
    c = vec4<f32>(vec3<f32>(0.62, 0.46, 0.22) * (0.8 + 0.4 * ss(0.017, -0.01, q.x)) * (0.82 + 0.3 * hair), 1.0);
  }
  if (glass) {
    let f = flame(i, t, flick);
    let fx = q.x / 0.004;
    let fz = (q.y + 0.016) / 0.008;
    let flame = exp(-fx * fx - fz * fz) * f;
    let g = mix(vec3<f32>(0.95, 0.78, 0.5), vec3<f32>(1.0, 0.97, 0.85), flame);
    c = vec4<f32>(g * (0.8 + 0.15 * abs(q.x) / r) * (0.9 + 0.16 * hair), 0.85 + 0.15 * flame);
  }
  return c;
}

fn inside_box(px: vec2<f32>, k: i32) -> bool {
  let box = su.v[SH0 + k * 4 + 3];
  return su.v[SH0 + k * 4].z > 0.0 && px.x > box.x && px.x < box.z && px.y > box.y && px.y < box.w;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let size = su.v[0].xy;
  let px = i.uv * size;
  let t = su.v[0].z;
  let scroll = su.v[0].w;
  let yv = su.v[1].x;
  let yf = su.v[1].y;
  let yh = su.v[1].z;
  let hc = su.v[1].w;
  let flick = su.v[2].y;
  let cloth_len = su.v[2].w;
  let ppp = su.v[3].x;
  let cx = (px.x - size.x * 0.5) / hc + scroll;
  let cy = (px.y - yv) / hc;
  // the cloth: past its ends, bare cotton on the spool
  var c = textureSampleLevel(cloth, samp, vec2<f32>(cx / cloth_len, clamp(cy, 0.0, 1.0)), 0.0).rgb;
  if (cx < 0.0 || cx > cloth_len) {
    c = vec3<f32>(0.84, 0.81, 0.73);
  }
  // the cotton's weave, which travels with the paint
  // (plain weave: each thread passes over one and under the next, a little uneven in its thickness)
  let wv = vec2<f32>(cx, cy) * hc / (2.2 * ppp);
  let cell = floor(wv);
  let fw = fract(wv) - 0.5;
  let over = (cell.x + cell.y) % 2.0;
  let warp = 1.0 - 4.0 * fw.x * fw.x;
  let weft = 1.0 - 4.0 * fw.y * fw.y;
  let slub = hash2(vec2<f32>(cell.x, floor(cell.y / 7.0))) * 0.5 + hash2(vec2<f32>(floor(cell.x / 9.0), cell.y)) * 0.5;
  c = c * (0.94 + 0.07 * mix(weft, warp, over) + 0.03 * (slub - 0.5));
  let under = c;
  if (px.y > yh - hc * 0.3 && px.y < yf + hc * 0.01) {
    // the tuna's spawn on the water; then the bodies under it, far to near, seen through the slick as
    // through the sea: a nearer one hides a farther one, with the water between the two showing as a
    // pale edge, so two figures never darken into one mass
    for (var k = 0; k < PATCHES; k = k + 1) {
      let p = spawn_patch(px, k, t, under);
      c = mix(c, p.rgb, p.a);
    }
    let water = c;
    var seen = 0.0;
    for (var k = 0; k < SHARKS; k = k + 1) {
      if (inside_box(px, k)) {
        let body = shark(px, k, water, false);
        let edge = 4.0 * body.a * (1.0 - body.a) * seen;
        c = mix(c, body.rgb, body.a);
        c = mix(c, water * 1.04, edge * 0.7);
        seen = max(seen, body.a);
      }
    }
    for (var k = 0; k < SHARKS; k = k + 1) {
      if (inside_box(px, k)) {
        let body = shark(px, k, c, true);
        c = mix(c, body.rgb, body.a);
      }
    }
  }
  // the cloth's slack between the spools, which stays where it hangs as the painting runs through it
  let slack = 1.0 + 0.03 * sin(px.x / size.x * 9.42 + 0.4 * sin(t * 0.37)) * (0.6 + 0.4 * sin(px.y / hc * 5.0));
  c = c * slack;
  // lit by the footlights from below, shadowed by the valance above
  let lit = footlight(px, t, flick);
  // (and it warms what it lights as well as brightening it: an oil lamp's glow on blue water reads
  // golden, not pale)
  c = c * lit + vec3<f32>(0.3, 0.17, 0.03) * max(lit.r - 0.78, 0.0) / 0.75;
  c = c * (1.0 - 0.35 * exp(-max(px.y - yv, 0.0) / (hc * 0.05)));
  let board = footboard(px, t, flick);
  c = mix(c, board.rgb, board.a);
  // the lamps' glow in the air round their chimneys
  let n = max(floor(size.x / (LAMP_GAP * hc)), 1.0);
  let li = clamp(floor(px.x / (size.x / n)), 0.0, n - 1.0);
  let g = vec2<f32>(px.x - lamp_x(li, hc, size.x), px.y - (yf - hc * 0.022)) / (hc * 0.05);
  c = c + vec3<f32>(1.0, 0.72, 0.38) * 0.35 * exp(-dot(g, g)) * flame(li, t, flick);
  let side = curtain(px, t);
  c = mix(c, side.rgb, side.a);
  let top = valance(px, t);
  c = mix(c, top.rgb, top.a);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
