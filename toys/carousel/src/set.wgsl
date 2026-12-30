// The set: a backdrop painted on canvas (the blue noon of the polar night over Kvaløya's snow, the far
// shore and the fishing boats' lamps along it), the fjord's surface beyond the water's cut, and the water
// itself, lit blue-green from above through the ripple tray, darker down into the deep. Painted in broad
// brush strokes, as a studio's scene painter lays a flat.

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

// a brush's stroke texture: streaks along `dir`, a bristle's grain across them
fn strokes(p: vec2<f32>, dir: vec2<f32>, scale: f32) -> f32 {
  let d = normalize(dir);
  let q = vec2<f32>(dot(p, d), dot(p, vec2<f32>(-d.y, d.x))) * scale;
  let s = vnoise(vec2<f32>(q.x * 0.25, q.y * 2.6)) * 0.65 + vnoise(vec2<f32>(q.x * 0.6, q.y * 7.0)) * 0.35;
  return s - 0.5;
}

// the mountains' line at x (m on the backdrop): Kvaløya's steep peaks near, the mainland's paler behind
fn ridge(x: f32, far: f32) -> f32 {
  // ridged noise: sharp peaks and saddles, as Kvaløya's alpine tops stand over the fjord
  var p = x * (0.07 - far * 0.025) + far * 17.0;
  var a = 0.55; var h = 0.0;
  for (var i = 0; i < 4; i++) {
    let n = 1.0 - abs(2.0 * vnoise(vec2<f32>(p, far * 7.0 + f32(i) * 3.1)) - 1.0);
    h += a * n * n;
    p = p * 2.1 + 1.7; a *= 0.45;
  }
  return (1.5 + 11.0 * h) * (1.0 - far * 0.35) + far * 2.5;
}

fn sky(x: f32, h: f32) -> vec3<f32> {
  // the noon twilight: ultramarine high, a rose band low where the sun is just under the horizon
  let t = clamp(h / 26.0, 0.0, 1.0);
  let high = vec3<f32>(0.06, 0.1, 0.3);
  let mid = vec3<f32>(0.2, 0.33, 0.6);
  let low = vec3<f32>(0.86, 0.56, 0.52);
  var c = mix(low, mid, smoothstep(0.0, 0.35, t));
  c = mix(c, high, smoothstep(0.3, 1.0, t));
  // brighter toward the south, to the left
  c += vec3<f32>(0.25, 0.12, 0.05) * exp(-(x + 8.0) * (x + 8.0) / 300.0) * (1.0 - smoothstep(0.0, 0.3, t));
  return c;
}

fn mountains(x: f32, h: f32, p: vec2<f32>) -> vec4<f32> {
  // returns colour and how much of it (0 sky)
  var col = vec3<f32>(0.0);
  var a = 0.0;
  for (var k = 1; k >= 0; k--) {
    let far = f32(k);
    let top = ridge(x, far);
    let cover = smoothstep(0.05, -0.05, h - top);
    if (cover > 0.0) {
      // snow lit rose on the slopes facing the south's glow, blue in the shade, dark rock in the gullies
      let slope = ridge(x + 0.4, far) - ridge(x - 0.4, far);
      let lit = clamp(0.5 - slope * 0.6, 0.0, 1.0);
      let rock = smoothstep(0.55, 0.75, fbm(vec2<f32>(x * 0.35, h * 0.9) + far * 5.0)) * smoothstep(top - 0.2, top - 3.0, h);
      var snow = mix(vec3<f32>(0.36, 0.44, 0.68), vec3<f32>(0.95, 0.78, 0.78), lit * smoothstep(top - 6.0, top, h));
      snow = mix(snow, vec3<f32>(0.12, 0.13, 0.22), rock * 0.8);
      snow = mix(snow, sky(x, 0.0) * vec3<f32>(0.8, 0.85, 1.0), far * 0.55);
      snow += strokes(p, vec2<f32>(1.0, slope * 2.0 + 0.3), 0.9) * 0.09;
      col = mix(col, snow, cover);
      a = max(a, cover);
    }
  }
  return vec4<f32>(col, a);
}

struct FO { @location(0) c: vec4<f32> };

@fragment fn fs_main(i: VO) -> FO {
  let px = i.uv * u.size;
  // screen to the backdrop's metres
  let x = (px.x - u.cx) / u.k;
  let up = u.yc - (px.y - u.cy) / u.k;
  let near = NEAR * sin(u.tilt);
  let shore = near + 4.2;
  let pm = vec2<f32>(x, up);
  var c: vec3<f32>;
  if (up > shore) {
    let h = up - shore;
    c = sky(x, h);
    c += strokes(pm, vec2<f32>(1.0, 0.08), 0.35) * 0.05;
    let m = mountains(x, h, pm);
    c = mix(c, m.rgb, m.a);
    // the shore's dark foot, and the boats' lamps along it
    let foot = smoothstep(0.7, 0.2, h);
    c = mix(c, vec3<f32>(0.05, 0.06, 0.1), foot);
    let cell = floor(x / 1.7);
    let lx = (cell + 0.2 + 0.6 * hash21(vec2<f32>(cell, 3.0))) * 1.7;
    let lamp = select(0.0, 1.0, hash21(vec2<f32>(cell, 9.0)) > 0.45);
    let ld = length(vec2<f32>((x - lx) * 1.6, (h - 0.35) * 2.0));
    c += vec3<f32>(1.0, 0.72, 0.35) * lamp * exp(-ld * ld * 60.0) * 1.5;
  } else if (up > near) {
    // the fjord's surface beyond the cut: the sky and shore mirrored, broken by ripples, darker near
    let v = (up - near) / (shore - near);
    let z = mix(-14.0, 60.0, v * v);
    let wav = vnoise(vec2<f32>(x * 0.6, z * 1.8 + u.t * 0.4)) - 0.5;
    let mh = 4.2 * (1.0 - v) + wav * (0.6 + 1.5 * (1.0 - v));
    c = sky(x, mh * 1.6) * 0.42;
    let m = mountains(x, mh * 1.6, pm);
    c = mix(c, m.rgb * 0.45, m.a);
    // the boats' lamps drawn down the water as streaks
    let cell = floor(x / 1.7);
    let lx = (cell + 0.2 + 0.6 * hash21(vec2<f32>(cell, 3.0))) * 1.7;
    let lamp = select(0.0, 1.0, hash21(vec2<f32>(cell, 9.0)) > 0.45);
    let streak = exp(-(x - lx + wav * 0.4) * (x - lx + wav * 0.4) * 40.0) * smoothstep(0.0, 0.8, v);
    c += vec3<f32>(1.0, 0.7, 0.35) * lamp * streak * 0.6 * (0.6 + 0.8 * wav);
    c = mix(c, vec3<f32>(0.05, 0.12, 0.18), (1.0 - v) * 0.5);
    c += strokes(pm, vec2<f32>(1.0, 0.0), 1.2) * 0.04;
    // the boil: the water's skin silvered where the herring break it
    let bx = exp(-x * x / (u.ball.w * u.ball.w * 1.4 + 1.0));
    c += vec3<f32>(0.8, 0.85, 0.9) * u.ball.y * bx * (1.0 - v) * (0.4 + 0.6 * vnoise(vec2<f32>(x * 3.0, u.t * 6.0)));
  } else {
    // under the water: at the cut's face, its height is how deep
    let y = (up - near) / cos(u.tilt);
    c = water(y);
    // the ripple tray's net of light near the top, and shafts of it down through the water
    c += vec3<f32>(0.35, 0.6, 0.62) * ripple(vec2<f32>(x, -y * 0.4), y) * 0.1;
    let shaft = pow(vnoise(vec2<f32>(x * 0.12 + y * 0.03, u.t * 0.05)), 3.0) * exp(y * 0.05);
    c += vec3<f32>(0.1, 0.22, 0.24) * shaft * 0.6;
    // the gauze hung between the set and the backdrop: a soft unevenness in the deep
    c *= 0.9 + 0.2 * fbm(pm * 0.06 + vec2<f32>(0.0, u.t * 0.01));
    c += strokes(pm, vec2<f32>(0.3, 1.0), 0.5) * 0.02 * (1.0 + y * 0.02);
    // the surface seen from below, a bright skin
    c += vec3<f32>(0.3, 0.45, 0.45) * exp(y * 1.6) * 0.6;
    // a slap's flash in the water
    c += vec3<f32>(0.4, 0.5, 0.5) * u.misc.z * exp(-((x * x) / (u.ball.w * u.ball.w * 6.0 + 1.0) + (y - u.ball.z) * (y - u.ball.z) / 80.0));
  }
  var o: FO;
  o.c = to_screen(max(c, vec3<f32>(0.0)));
  return o;
}
