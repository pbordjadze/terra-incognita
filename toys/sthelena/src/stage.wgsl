// The show, each frame: the painted cloth cranked past the opening (sampled at the scroll), its cotton
// and its slack, the pieces moved over it, the oil lamps of the footlights lighting it from below, and
// the proscenium's valance above.
@group(0) @binding(1) var cloth: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

const LAMP_GAP: f32 = 0.2;

fn lamp_x(i: f32, hc: f32, w: f32) -> f32 {
  let n = max(floor(w / (LAMP_GAP * hc)), 1.0);
  return (i + 0.5) * w / n;
}

// The footlights' warmth on the cloth at `px` (1 is the hall's own light).
fn footlight(px: vec2<f32>, t: f32, flick: f32) -> f32 {
  let w = su.v[0].x;
  let yf = su.v[1].y;
  let hc = su.v[1].w;
  let up = max(yf - px.y, 0.0) / hc;
  var l = 0.84 + 0.2 * exp(-up / 0.2);
  let n = max(floor(w / (LAMP_GAP * hc)), 1.0);
  for (var i = 0.0; i < n; i = i + 1.0) {
    let x = lamp_x(i, hc, w);
    let dx = (px.x - x) / (hc * 0.09);
    let f = 1.0 + flick * 0.05 * sin(t * (7.0 + i * 1.3) + i * 4.0) * sin(t * (2.3 + i * 0.7));
    l = l + 0.13 * exp(-dx * dx - up * 9.0) * f;
  }
  return l;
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
  return vec4<f32>(c * (0.8 + 0.2 * footlight(px, t, 0.0)), max(edge, 1.0 - fringe));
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
  let q = vec2<f32>((px.x - x) / hc, (px.y - yf) / hc);
  // the brass font and the chimney's swell
  let font = abs(q.x) < 0.017 - q.y * 0.2 && q.y > -0.004 && q.y < 0.016;
  let sw = (q.y + 0.017) / 0.008;
  let r = 0.0085 + 0.004 * exp(-sw * sw);
  let glass = abs(q.x) < r && q.y > -0.045 && q.y <= -0.004;
  if (font) {
    c = vec4<f32>(vec3<f32>(0.62, 0.46, 0.22) * (0.8 + 0.4 * ss(0.017, -0.01, q.x)), 1.0);
  }
  if (glass) {
    let f = 1.0 + flick * 0.06 * sin(t * (7.0 + i * 1.3) + i * 4.0);
    let fx = q.x / 0.004;
    let fz = (q.y + 0.016) / 0.008;
    let flame = exp(-fx * fx - fz * fz) * f;
    let g = mix(vec3<f32>(0.95, 0.78, 0.5), vec3<f32>(1.0, 0.97, 0.85), flame);
    c = vec4<f32>(g * (0.85 + 0.15 * abs(q.x) / r), 0.85 + 0.15 * flame);
  }
  return c;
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
  let f = su.v[2].x;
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
  let wv = vec2<f32>(cx, cy) * hc / (1.4 * ppp);
  c = c * (0.975 + 0.05 * hash2(floor(wv)) * (0.5 + 0.5 * sin(wv.x * 3.14159)));
  let under = c;
  if (px.y > yh - hc * 0.04 && px.y < yf + hc * 0.01) {
    for (var k = 0; k < PATCHES; k = k + 1) {
      let p = spawn_patch(px, k, t, under);
      c = mix(c, p.rgb, p.a);
    }
    for (var k = 0; k < SHARKS; k = k + 1) {
      let box = su.v[SH0 + k * 4 + 3];
      if (su.v[SH0 + k * 4].z > 0.0 && px.x > box.x && px.x < box.z && px.y > box.y && px.y < box.w) {
        let body = shark_body(px, k, c);
        c = mix(c, body.rgb, body.a);
        let fin = shark_fins(px, k);
        c = mix(c, fin.rgb, fin.a);
      }
    }
    var white = 0.0;
    for (var k = 0; k < RINGS; k = k + 1) {
      white = max(white, ring(px, k, yh, f));
    }
    c = mix(c, vec3<f32>(0.92, 0.94, 0.93), white * 0.75);
  }
  // the cloth's slack between the spools, which stays where it hangs as the painting runs through it
  let slack = 1.0 + 0.03 * sin(px.x / size.x * 9.42 + 0.4 * sin(t * 0.37)) * (0.6 + 0.4 * sin(px.y / hc * 5.0));
  c = c * slack;
  // lit by the footlights from below, shadowed by the valance above
  let lit = footlight(px, t, flick);
  let warm = clamp((lit - 0.84) * 3.0, 0.0, 1.0);
  c = c * lit * mix(vec3<f32>(1.0), vec3<f32>(1.04, 0.98, 0.88), warm);
  c = c * (1.0 - 0.3 * exp(-max(px.y - yv, 0.0) / (hc * 0.03)));
  let board = footboard(px, t, flick);
  c = mix(c, board.rgb, board.a);
  let top = valance(px, t);
  c = mix(c, top.rgb, top.a);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
