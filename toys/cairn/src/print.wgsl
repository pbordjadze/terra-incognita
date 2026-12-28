// The print, made as Hill and Adamson made theirs: the paper negative (writing paper, iodized, sensitised
// with gallo-nitrate of silver, exposed in the camera, developed, fixed and waxed), its sky inked out by
// hand, laid on a sheet of salted paper brushed with silver nitrate and printed out in the sun. The image
// lies in the paper's fibres: the negative's own uneven paper prints through as a mottle in the half tones,
// the bold masses and edges come clear, and the browns run toward red and purple.

@group(0) @binding(1) var neg: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

// the paper's fibres: long thin strokes at every angle, a few to a millimetre
fn fibres(mm: vec2<f32>, seed: f32) -> f32 {
  var s = 0.0;
  for (var k = 0; k < 3; k++) {
    let a = f32(k) * 2.1 + seed;
    let d = vec2<f32>(cos(a), sin(a));
    let along = dot(mm, d);
    let across = dot(mm, vec2<f32>(-d.y, d.x));
    s += noise(vec2<f32>(along * 0.7, across * 9.0) + f32(k) * 31.0);
  }
  return s / 3.0;
}

// the edge of the coat of silver nitrate the brush laid on the salted sheet (mm in from the edge)
fn brushed(mm: vec2<f32>, size: vec2<f32>, seed: f32) -> f32 {
  let left = mm.x;
  let right = size.x - mm.x;
  let top = mm.y;
  let bottom = size.y - mm.y;
  // the strokes ran across the sheet: their ends ragged at the sides, their edges straighter at top and foot
  let side = min(left, right) - 3.2 - 2.4 * fbm(vec2<f32>(mm.y * 0.09, seed + select(0.0, 5.0, left > right))) - 0.9 * noise(vec2<f32>(mm.y * 1.3, seed));
  let end = min(top, bottom) - 2.6 - 1.2 * fbm(vec2<f32>(mm.x * 0.05, seed + select(2.0, 8.0, top > bottom)));
  return clamp(min(side, end) / 0.6, 0.0, 1.0);
}

fn seg(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
  let pa = p - a;
  let ba = b - a;
  let h = clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0);
  return length(pa - ba * h);
}

// the arrow that passes the cairn on (the platforms' sharing mark: a tray, an arrow up out of it), in the
// print's deepest brown on a pale disc, as if laid on the print: its ink 0..1
fn arrow(px: vec2<f32>) -> vec2<f32> {
  let s = u.arrow.w;
  let p = (px - u.arrow.xy) / max(s, 1.0);
  let disc = smoothstep(1.55, 1.45, length(p));
  let w = 0.11;
  var d = seg(p, vec2(0.0, 0.25), vec2(0.0, -0.85));
  d = min(d, seg(p, vec2(0.0, -0.85), vec2(-0.32, -0.53)));
  d = min(d, seg(p, vec2(0.0, -0.85), vec2(0.32, -0.53)));
  d = min(d, seg(p, vec2(-0.32, -0.25), vec2(-0.62, -0.25)));
  d = min(d, seg(p, vec2(-0.62, -0.25), vec2(-0.62, 0.8)));
  d = min(d, seg(p, vec2(-0.62, 0.8), vec2(0.62, 0.8)));
  d = min(d, seg(p, vec2(0.62, 0.8), vec2(0.62, -0.25)));
  d = min(d, seg(p, vec2(0.62, -0.25), vec2(0.32, -0.25)));
  let line = smoothstep(w + 1.2 / s, w, d);
  return vec2<f32>(disc, line) * u.arrow.z;
}

@fragment fn fs_print(i: VO) -> @location(0) vec4<f32> {
  let px = i.pos.xy;
  // the negative's width is the picture's (a whole plate, 8½ inches): millimetres on the paper
  let mm_px = 216.0 / u.full.x;
  let mm = px * mm_px;
  let size = u.full * mm_px;
  let seed = u.print.x;
  // the lens: soft toward the edges, darker in the corners
  let c = (i.uv - 0.5) * vec2<f32>(1.0, u.full.y / u.full.x);
  let off = dot(c, c);
  var light = textureSample(neg, samp, i.uv).r;
  let blur = 0.0012 + 0.006 * off;
  light = mix(light, 0.25 * (textureSample(neg, samp, i.uv + vec2(blur, 0.0)).r + textureSample(neg, samp, i.uv - vec2(blur, 0.0)).r
    + textureSample(neg, samp, i.uv + vec2(0.0, blur)).r + textureSample(neg, samp, i.uv - vec2(0.0, blur)).r), 0.7);
  let raw = light;
  light *= 1.0 - 0.28 * smoothstep(0.08, 0.6, off);
  // the negative's density: silver iodide developed toward its shoulder
  var dn = 1.75 * (1.0 - exp(-1.35 * max(light, 0.0)));
  // its paper: the sheet's uneven thickness and its fibres hold back light of their own
  let mottle = fbm(mm * 0.28 + seed) - 0.5;
  dn += 0.2 + 0.22 * mottle + 0.09 * (fibres(mm * 1.3, seed) - 0.5) + 0.08 * (fbm(mm * 0.07 + seed * 3.0) - 0.5);
  // Hill's ink over the sky: brushed on the negative down to the hills' line and round the cairn, opaque,
  // a hair off the edge where the hand went round it
  let w = world_of(px * (u.res / u.full));
  let edge = u.view.w + 0.05 + 0.07 * fbm(vec2<f32>(w.x * 0.8, seed)) + 0.02 * noise(vec2<f32>(w.x * 14.0, seed + 3.0));
  let above = smoothstep(edge, edge + 0.04 + 0.03 * noise(vec2(w.x * 3.0, 1.0)), w.y);
  let sky = smoothstep(1.0, 1.2, raw + 0.08 * (noise(mm * 0.9 + seed) - 0.5));
  let ink = above * sky;
  // the brush's strokes ran across the sky: the ink lies thicker in some, thinner in others
  let stroke = fbm(vec2<f32>(mm.x * 0.02 + seed, mm.y * 0.16));
  dn = mix(dn, 2.4, ink * (0.5 + 0.4 * smoothstep(0.35, 0.65, stroke)));
  // printed out in the sun through the negative: as the print comes up, the shadows come first
  let through = pow(10.0, -dn);
  let printed = 1.0 - exp(-7.5 * through * u.t.z);
  // salted paper: the image in its fibres, a little uneven in the coat
  let coat = brushed(mm, size, seed);
  var dp = printed * coat * (0.94 + 0.08 * fibres(mm * 0.8, seed + 2.0));
  dp = clamp(dp, 0.0, 1.0);
  // the colour: the paper's warm white, then the browns, toward red in the middle and purple in the deep
  let paper = vec3<f32>(0.955, 0.925, 0.845);
  let mid = vec3<f32>(0.6, 0.41, 0.31);
  let deep = vec3<f32>(0.19, 0.1, 0.105);
  let warm = u.print.w;
  var col = mix(paper, mid + vec3<f32>(0.04, 0.0, -0.03) * warm, smoothstep(0.0, 0.55, dp));
  col = mix(col, deep, smoothstep(0.45, 1.0, dp));
  // the sheet's own surface: matte, a faint tooth
  col *= 0.985 + 0.03 * noise(mm * 4.0 + seed);
  if (u.arrow.z > 0.002) {
    let a = arrow(px);
    col = mix(col, paper, a.x * 0.85);
    col = mix(col, deep, a.y);
  }
  return vec4<f32>(col, 1.0);
}
