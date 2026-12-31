// The print, made as Hill and Adamson made theirs: the lens's focus on the cairn (what is nearer spread into
// a disc), the paper negative (writing paper, iodized, sensitised with gallo-nitrate of silver, exposed in
// the camera, developed, fixed and waxed; its sky left uninked here, as they left some, so the day's weather
// shows), laid on a sheet of salted paper brushed with silver nitrate and printed out in the sun. The image
// lies in the paper's fibres: where the negative is thin (the print's darks) its paper's fibres and clumps
// hold back light and print as pale flecks and threads in the chocolate; where it is dense (the sky) thin
// spots in it print as clouds of fine brown specks; the light over the sheet is uneven, its edges soft and
// ragged where the brush's coat ran out, its corners rounded off. The colours are read from the Met's scans
// of their prints (SOURCES.md).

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

// the lens's blur at a nearness (one over the distance, m): focused on the cairn, 4.2 m off; what is nearer
// spreads as a disc, the far distance a little (px of the full picture)
fn coc(near: f32) -> f32 {
  let f = 1.0 / 4.2;
  let k = u.full.x / 1179.0;
  return clamp(select(4.0 * (f - near), 40.0 * (near - f), near > f), 0.0, 16.0) * k;
}

// the light the lens throws at a pixel: each point of the negative spread over its own disc, so a near
// boulder's blur runs out over the sharp snow behind it (each point's disc gathered where it reaches)
fn lens(uv: vec2<f32>, px: vec2<f32>) -> f32 {
  let c0 = textureSampleLevel(neg, samp, uv, 0.0).rg;
  let wy = u.view.y - (px.y - 0.5 * u.full.y) / u.view.z;
  let row = max(u.view.w - wy, 0.0) / (4.2 * u.view.w);
  let reach = max(coc(c0.y), coc(row));
  let texel = 1.0 / u.full;
  if (reach < 1.5) {
    // (sharp: the paper negative's own softness, a pixel or so)
    let b = 0.8 * texel;
    let soft = 0.25 * (textureSampleLevel(neg, samp, uv + vec2(b.x, 0.0), 0.0).r + textureSampleLevel(neg, samp, uv - vec2(b.x, 0.0), 0.0).r
      + textureSampleLevel(neg, samp, uv + vec2(0.0, b.y), 0.0).r + textureSampleLevel(neg, samp, uv - vec2(0.0, b.y), 0.0).r);
    return mix(c0.x, soft, 0.5);
  }
  var sum = c0.x;
  var wsum = 1.0;
  for (var k = 0; k < 32; k++) {
    let rad = reach * sqrt((f32(k) + 0.5) / 32.0);
    let a = f32(k) * 2.39996;
    let o = vec2<f32>(cos(a), sin(a)) * rad;
    let c = textureSampleLevel(neg, samp, uv + o * texel, 0.0).rg;
    let wk = clamp(coc(c.y) - rad + 1.0, 0.0, 1.0);
    sum += c.x * wk;
    wsum += wk;
  }
  return sum / wsum;
}

// the salted paper's browns, from its white to its deepest, as measured from the Met's scans (SOURCES.md):
// the paper's warm white, a cream, a straw tan, the red-brown of a shaded wall, chocolate, and the deepest
// shadow's cool purple-brown. The toning is uneven over a sheet (`tone` 0..1): where it went further the
// darks turn purple and cool, where less a redder brown, and the lights a little yellower.
fn browns(dp: f32, tone: f32) -> vec3<f32> {
  let paper = vec3<f32>(0.955, 0.935, 0.87);
  let cream = mix(vec3<f32>(0.925, 0.865, 0.745), vec3<f32>(0.92, 0.87, 0.78), tone);
  let tan = mix(vec3<f32>(0.80, 0.64, 0.48), vec3<f32>(0.76, 0.63, 0.53), tone);
  let red = mix(vec3<f32>(0.55, 0.37, 0.27), vec3<f32>(0.49, 0.37, 0.32), tone);
  let choc = mix(vec3<f32>(0.34, 0.235, 0.19), vec3<f32>(0.31, 0.245, 0.24), tone);
  let deep = mix(vec3<f32>(0.235, 0.18, 0.16), vec3<f32>(0.205, 0.175, 0.185), tone);
  var c = mix(paper, cream, smoothstep(0.03, 0.18, dp));
  c = mix(c, tan, smoothstep(0.15, 0.4, dp));
  c = mix(c, red, smoothstep(0.35, 0.62, dp));
  c = mix(c, choc, smoothstep(0.58, 0.84, dp));
  return mix(c, deep, smoothstep(0.82, 1.0, dp));
}

// how far inside the printed image a point is (mm): its corners rounded off, its edge ragged
fn image_edge(mm: vec2<f32>, size: vec2<f32>, seed: f32) -> f32 {
  let rr = 13.0;
  let q = abs(mm - 0.5 * size) - (0.5 * size - 4.5 - rr);
  let dc = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - rr;
  return -dc - 1.6 * fbm(mm * 0.12 + seed * 4.0) - 0.5 * noise(mm * 1.1 + seed);
}

@fragment fn fs_print(i: VO) -> @location(0) vec4<f32> {
  let px = i.pos.xy;
  // the negative's width is the picture's (a whole plate, 8½ inches): millimetres on the paper
  let mm_px = 216.0 / u.full.x;
  let mm = px * mm_px;
  let size = u.full * mm_px;
  let seed = u.print.x;
  // the lens: its focus, then softer and darker toward the corners
  let c = (i.uv - 0.5) * vec2<f32>(1.0, u.full.y / u.full.x);
  let off = dot(c, c);
  var light = lens(i.uv, px);
  light *= 1.0 - 0.3 * smoothstep(0.08, 0.6, off);
  // the light uneven over the sheet: the negative's own thickness, the sun on the printing frame
  light *= 1.0 + 0.3 * (fbm(mm * 0.012 + seed * 2.0) - 0.5) + 0.06 * (i.uv.x - 0.5);
  // the negative's density: silver iodide developed toward its shoulder
  var dn = 2.25 * (1.0 - exp(-1.6 * max(light, 0.0)));
  let thin = 1.0 - smoothstep(0.35, 1.5, dn);
  // its paper: the sheet's uneven thickness, a mottle of a few millimetres
  dn += 0.2 + (0.14 + 0.12 * thin) * (fbm(mm * 0.28 + seed) - 0.5) + 0.08 * (fbm(mm * 0.07 + seed * 3.0) - 0.5);
  // where the negative is thin, its paper's clumps and fibres hold light back: pale flecks and threads
  let clouds = smoothstep(0.35, 0.75, fbm(mm * 0.09 + seed * 5.0));
  let fl = cells(mm * 1.25 + seed * 11.0);
  let fleck = smoothstep(0.24, 0.08, fl.x) * step(fl.y, 0.2 + 0.55 * clouds);
  let thread = smoothstep(0.6, 0.7, fibres(mm * 0.8, seed + 1.0));
  dn += thin * (0.55 * fleck + 0.35 * thread + 0.12 * (fibres(mm * 1.3, seed) - 0.5));
  // where it is dense, its thin spots let light through: clouds of fine dark specks in the sky and snow
  let sp = cells(mm * 1.6 + seed * 7.0);
  let speck = smoothstep(0.22, 0.06, sp.x) * step(sp.y, 0.55 * clouds);
  dn -= (1.0 - thin) * 0.45 * speck;
  // printed out in the sun through the negative: as the print comes up, the shadows come first
  let through = pow(10.0, -dn);
  let printed = 1.0 - exp(-11.0 * through * u.t.z);
  // salted paper: the image in its fibres, a little uneven in the coat; its corners rounded, its edges where
  // the brush's coat ran out soft and ragged
  let inside = image_edge(mm, size, seed);
  let coat = min(brushed(mm, size, seed), clamp(inside / 1.4, 0.0, 1.0));
  var dp = printed * coat * (0.94 + 0.08 * fibres(mm * 0.8, seed + 2.0));
  // the coat laid on unevenly by the brush, in strokes across the sheet: a little more printed in some
  dp *= 1.0 + 0.14 * (fbm(vec2<f32>(mm.x * 0.006, mm.y * 0.045) + seed * 6.0) - 0.5);
  dp = clamp(dp, 0.0, 1.0);
  // the toning, uneven over the sheet in broad clouds
  let tone = smoothstep(0.3, 0.7, fbm(mm * 0.009 + seed * 9.0));
  var col = browns(dp, tone);
  // just outside the image, the coat a little yellowed where the sun reached it through the negative's edge
  let margin = smoothstep(-5.0, 0.0, inside) * smoothstep(0.6, 0.0, coat);
  col = mix(col, vec3<f32>(0.86, 0.81, 0.64), 0.45 * margin * (0.6 + 0.4 * fbm(mm * 0.3 + seed)));
  // the warmth of the day's toning
  col += vec3<f32>(0.015, 0.0, -0.015) * (u.print.w - 0.5);
  // the sheet's own surface: matte, a faint tooth
  col *= 0.985 + 0.03 * noise(mm * 4.0 + seed);
  if (u.arrow.z > 0.002) {
    let a = arrow(px);
    let paper = vec3<f32>(0.945, 0.915, 0.835);
    col = mix(col, paper, a.x * 0.85);
    col = mix(col, vec3<f32>(0.17, 0.115, 0.12), a.y);
  }
  return vec4<f32>(col, 1.0);
}
