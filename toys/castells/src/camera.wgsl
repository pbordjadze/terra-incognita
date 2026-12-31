// The stage and the camera. Chomón's trick films were shot in a glass-roofed studio against painted
// flats; here the flat is the bullring at Tarragona, painted in distemper on canvas: the sand, the red
// boards of the barrera, the tiers of the stands with their crowd dabbed in, the arcade along the top,
// and the sky. The dolls (`tex`, premultiplied: what the painter set out for this exposure) stand in
// front of it. Then the camera: one exposure a turn of the crank, each a little lighter or darker than
// the last (p1.x), the film a little differently in the gate (p0.xy, p0.z), on orthochromatic stock,
// blind to red and quick to blue, so the red boards and shirts go dark and the sky burns white; the
// print's grain new every frame (p0.w), dust; the print dyed in a bath of amber tint
// (p1.w: the tint's strength), and the projector's fall-off.
// The stencil colour: below the dolls in the same sheet, at a quarter of the picture's size, each seat's dye
// as a Pathé colourist brushed it through a stencil cut for the frame; it takes the place of the amber bath
// where it lies, strongly on the light parts of the print and hardly on the dark.
// The iris: an early camera's iris closing round the thing to watch (p1.z: its radius, px, 0 open; p1.w:
// its centre's height, px, on the tower's axis).
// u.time: the tower's lean toward a fall, signed (-1 left .. 1 right): the stands on that side rock;
// u.scale: pixels a metre; u.center: the axis's foot on the screen (px); p1.y: pixels a point;
// p1.x: the exposure, negative for Reduce Motion (the camera holds still).

fn sq(x: f32) -> f32 { return x * x; }

// orthochromatic: almost nothing from red, most from blue and green
fn ortho(c: vec3<f32>) -> f32 {
  return dot(c, vec3<f32>(0.06, 0.46, 0.48));
}

// The painted flat at a screen point, in metres above the sand's front edge (y up) and across (x).
fn flat(m: vec2<f32>, ppp: f32, s: f32, sway: f32, e: f32) -> vec3<f32> {
  let sand = vec3<f32>(0.78, 0.62, 0.4);
  let boards = vec3<f32>(0.6, 0.16, 0.12);
  var c = sand;
  // the sand: raked, darker toward the boards, a few footprints of paint
  let rake = noise2(vec2<f32>(m.x * 2.0, m.y * 9.0)) * 0.08 + noise2(m * 0.7) * 0.06;
  c = sand * (0.92 + rake - 0.04 * m.y);
  // the barrera: boards with a pale rail on top, and its shadow on the sand
  let b0 = 1.85;
  let b1 = 3.0;
  if (m.y > b0 - 0.25 && m.y < b0) {
    c = c * (0.75 + 0.25 * (b0 - m.y) / 0.25);
  }
  if (m.y >= b0 && m.y < b1) {
    let plank = abs(fract(m.x / 0.32) - 0.5);
    let grain = noise2(vec2<f32>(m.x * 3.0, m.y * 30.0)) * 0.1;
    c = boards * (0.85 + grain + select(0.0, -0.25, plank > 0.47));
    if (m.y > b1 - 0.14) { c = vec3<f32>(0.86, 0.82, 0.72) * (0.9 + grain); }
    // the burladeros' doors, painted darker
    let door = abs(fract(m.x / 9.0 + 0.3) - 0.5) * 9.0;
    if (door < 0.9 && m.y < b1 - 0.14) { c = c * 0.7; }
  }
  // the stands: tier on tier of people dabbed in, smaller and paler as they climb away
  let s0 = 3.15;
  let s1 = 8.2;
  if (m.y >= b1 && m.y < s0) { c = vec3<f32>(0.2, 0.17, 0.15); }
  if (m.y >= s0 && m.y < s1) {
    let up = (m.y - s0) / (s1 - s0);
    let row_h0 = mix(0.46, 0.26, up);
    let stone = vec3<f32>(0.7, 0.67, 0.6);
    // the stands are cut into sections by stairways, at uneven spacing; each section has its own crowd: a
    // colla's supporters sitting together in their shirts, a full block or a thin one, some seats empty
    // (a smooth warp of x, so a section's edge always falls in its stairway: a stepped one left a seam)
    let sw = 6.5;
    let sx = m.x / sw + 0.37;
    let wx = sx + 0.22 * sin(sx * 1.7 + 0.6);
    let sec = floor(wx);
    let in_sec = fract(wx) * sw / (1.0 + 0.374 * cos(sx * 1.7 + 0.6));
    let hs = hash2(vec2<f32>(sec, 11.0));
    let hs2 = hash2(vec2<f32>(sec, 17.0));
    // each section built and filled in its own way: rows a little taller or shorter, set higher or lower,
    // seats wider or narrower, so the stands don't repeat
    let row_k = 0.84 + 0.34 * hash2(vec2<f32>(sec, 31.0));
    let row_off = hash2(vec2<f32>(sec, 37.0));
    let seat_k = 0.85 + 0.35 * hash2(vec2<f32>(sec, 41.0));
    let kinds = array<vec3<f32>, 6>(
      vec3<f32>(0.25, 0.22, 0.2), vec3<f32>(0.75, 0.3, 0.26), vec3<f32>(0.86, 0.83, 0.75),
      vec3<f32>(0.34, 0.42, 0.66), vec3<f32>(0.5, 0.42, 0.32), vec3<f32>(0.3, 0.55, 0.42));
    let colla = kinds[u32(hs * 5.99)];
    // the block's rows: where the colla sits within its section
    let b_lo = floor(hs2 * 4.0);
    let b_hi = b_lo + 3.0 + floor(hash2(vec2<f32>(sec, 23.0)) * 6.0);
    let full = 0.55 + 0.4 * hash2(vec2<f32>(sec, 29.0));
    var paint = stone * (0.55 + 0.1 * noise2(m * 2.0));
    // rows not all one height: the painter's lines wander
    let wob = 0.04 * sin(m.x * 0.9 + sec * 2.1);
    let row_h = row_h0 * row_k;
    let row = (m.y - s0 + wob) / row_h + row_off;
    let ri = floor(row);
    let fr = fract(row);
    let seat_w = mix(0.4, 0.24, up) * seat_k;
    // the side the tower leans toward: its people rock in their seats and lift, all together
    let rise = clamp(m.x * sway / 5.0, 0.0, 1.0);
    let jx = m.x / seat_w + hash2(vec2<f32>(ri, 3.0 + sec)) * 7.0;
    for (var k = -1; k <= 1; k = k + 1) {
      let si = floor(jx) + f32(k);
      let h = hash2(vec2<f32>(si, ri));
      let h2 = hash2(vec2<f32>(si + 0.5, ri * 1.3));
      let h3 = hash2(vec2<f32>(si * 0.7, ri + 5.0));
      if (h > full) { continue; }
      let cx = si + 0.5 + (h2 - 0.5) * 0.7;
      let beat = sin(e * 1.4 + h * 2.0);
      let dx = jx - cx - rise * 0.22 * beat;
      let bob = rise * (0.05 + 0.04 * beat);
      let fb = fr - bob;
      var cloth = kinds[u32(h3 * 5.99)];
      if (ri >= b_lo && ri <= b_hi && h3 < 0.8) { cloth = colla; }
      // build: broad or narrow shoulders, sitting low or sitting up, some leaning to talk
      let wide = 0.75 + 0.6 * h2;
      let tall = 0.85 + 0.35 * h3;
      let lean = (h - 0.5) * 0.5;
      let bx = (dx - lean * (fb - 0.1)) / wide;
      let by = (fb - 0.1) / (0.62 * tall);
      // shoulders: squarer than a dome, narrowing to the neck
      let qx = abs(bx) * 1.3;
      let qy = (by - 0.25) * 1.2;
      let body = max(length(vec2<f32>(qx, max(qy, 0.0) * 1.4)) * 0.9 + 0.1 * qx, abs(qy));
      let head = length(vec2<f32>((dx - lean * 0.6) * 1.15, (fb - 0.62 * tall - 0.12) * 1.3));
      paint = mix(paint, cloth * (0.78 + 0.3 * h2), smoothstep(0.62, 0.5, body));
      paint = mix(paint, vec3<f32>(0.78, 0.6, 0.5) * (0.8 + 0.25 * h), smoothstep(0.27, 0.17, head));
    }
    // the stairway between sections: bare stone steps
    if (in_sec < 0.55) {
      paint = stone * (0.82 + 0.12 * select(0.0, 1.0, fract(row * 2.0) < 0.5));
    }
    // the painter kept the stands quiet behind the players: the crowd's colours pulled together
    // (the side on its feet stands out a little from the quiet)
    c = mix(paint, vec3<f32>(0.42, 0.37, 0.33), 0.62 - 0.22 * rise) * (0.74 + 0.1 * rise);
    // the roof's shadow over the upper stands, and the painter's haze
    c = c * mix(1.0, 0.72, smoothstep(0.55, 1.0, up));
    c = mix(c, vec3<f32>(0.7, 0.7, 0.72), up * 0.2);
  }
  // the arcade: arches in shadow, columns lit
  let a1 = 10.2;
  if (m.y >= s1 && m.y < a1) {
    let col = abs(fract(m.x / 1.6) - 0.5) * 1.6;
    let arch = (m.y - s1 - 1.25) / 0.6;
    let open = col > 0.16 && (m.y < s1 + 1.25 || sq(arch) + sq((col - 0.8) / 0.64) < 1.0);
    c = vec3<f32>(0.85, 0.8, 0.7) * (0.9 + 0.1 * noise2(m * 3.0));
    if (open && m.y > s1 + 0.12) { c = vec3<f32>(0.22, 0.2, 0.2); }
    if (m.y > a1 - 0.35) { c = vec3<f32>(0.9, 0.86, 0.76); }
  }
  // the sky: painted pale, a cloud or two brushed in
  if (m.y >= a1) {
    let up = clamp((m.y - a1) / 8.0, 0.0, 1.0);
    let cloud = smoothstep(0.55, 0.8, noise2(vec2<f32>(m.x * 0.12, m.y * 0.35)) * 0.7 + noise2(m * 0.5) * 0.3);
    c = mix(vec3<f32>(0.62, 0.72, 0.86), vec3<f32>(0.45, 0.6, 0.85), up);
    c = mix(c, vec3<f32>(0.93, 0.92, 0.9), cloud * 0.6);
  }
  // the canvas weave under the paint
  let weave = (noise2(m * s / (1.6 * ppp)) - 0.5) * 0.04;
  return c * (1.0 + weave);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.y, 1.0);
  let still = select(0.0, 1.0, u.p1.x < 0.0);
  let expo = abs(u.p1.x);
  let e = u.p0.w;
  let s = max(u.scale, 1.0);
  // the film in the gate: a little shift and turn this frame
  let c0 = size * 0.5;
  let q = px - c0;
  let r = u.p0.z;
  let qs = vec2<f32>(cos(r) * q.x + sin(r) * q.y, -sin(r) * q.x + cos(r) * q.y) + c0 - u.p0.xy;
  let m = vec2<f32>((qs.x - u.center.x) / s, (u.center.y - qs.y) / s);
  let full = vec2<f32>(size.x, size.y + ceil(size.y * 0.25));
  let doll = textureSample(tex, samp, qs / full);
  let dye = textureSample(tex, samp, (qs * 0.25 + vec2<f32>(0.0, size.y)) / full);
  var col = flat(m, ppp, s, u.time, e) * (1.0 - doll.a) + doll.rgb;
  // the studio's light: brighter high and to the left, where the glass roof lets in most
  let uv = px / size;
  let lamp = 1.04 - 0.16 * length((uv - vec2<f32>(0.32, 0.25)) * vec2<f32>(0.9, 0.6));
  var lum = ortho(col) * lamp;
  // the exposure, and the stock's curve: a toe in the shadows, the highlights soon blocked
  lum = clamp(lum * expo * 1.12, 0.0, 1.0);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.9);
  // the grain: silver clumps, new each frame
  let cell = floor(px / (1.3 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.06 * (0.3 + 2.0 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);
  // dust on the print: a white speck (dirt on the negative prints light) or a dark one, now and then
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.5 + 3.0 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.8) * (1.0 - still);
    let to = select(0.08, 0.98, hash2(vec2<f32>(e, 9.0 + f32(i))) > 0.5);
    lum = mix(lum, to, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // the projector's fall-off at the corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.35;
  lum = lum * (1.0 - 0.38 * vig * vig * vig);
  // the iris, closing round the thing to watch: a soft black edge
  let ir = u.p1.z;
  if (ir > 0.5) {
    let d = length(px - vec2<f32>(u.center.x, u.p1.w));
    lum = lum * (1.0 - smoothstep(ir * 0.82, ir, d));
  }
  // the tint bath: the dye takes in the clear parts of the print, so the lights go amber, the blacks stay;
  // where a stencil's dye was brushed on, it takes the bath's place
  var tint = vec3<f32>(1.0, 0.8, 0.47);
  if (dye.a > 0.002) {
    let c = clamp(dye.rgb / dye.a, vec3<f32>(0.0), vec3<f32>(1.0));
    tint = mix(tint, c, clamp(dye.a, 0.0, 1.0));
  }
  let deep = vec3<f32>(0.05, 0.035, 0.025);
  let out = deep + (tint - deep) * lum;
  return vec4<f32>(out, 1.0);
}
