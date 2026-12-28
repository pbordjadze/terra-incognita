// The stage and the camera. Chomón's trick films were shot in a glass-roofed studio against painted
// flats; here the flat is the bullring at Tarragona, painted in distemper on canvas: the sand, the red
// boards of the barrera, the tiers of the stands with their crowd dabbed in, the arcade along the top,
// and the sky. The dolls (`tex`, premultiplied: what the painter set out for this exposure) stand in
// front of it. Then the camera: one exposure a turn of the crank, each a little lighter or darker than
// the last (p1.x), the film a little differently in the gate (p0.xy, p0.z), on orthochromatic stock,
// blind to red and quick to blue, so the red boards and shirts go dark and the sky burns white; the
// print's grain new every frame (p0.w), dust and a scratch; the print dyed in a bath of amber tint
// (p1.w: the tint's strength), and the projector's fall-off.
// u.scale: pixels a metre; u.center: the axis's foot on the screen (px); p1.y: pixels a point;
// p1.z: 1 for Reduce Motion (the camera holds still).

fn sq(x: f32) -> f32 { return x * x; }

// orthochromatic: almost nothing from red, most from blue and green
fn ortho(c: vec3<f32>) -> f32 {
  return dot(c, vec3<f32>(0.06, 0.46, 0.48));
}

// The painted flat at a screen point, in metres above the sand's front edge (y up) and across (x).
fn flat(m: vec2<f32>, ppp: f32, s: f32) -> vec3<f32> {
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
    let row_h = mix(0.46, 0.26, up);
    let row = (m.y - s0) / row_h;
    let ri = floor(row);
    let fr = fract(row);
    let stone = vec3<f32>(0.7, 0.67, 0.6);
    // each row the painter dabbed in people: a body, a head, never evenly spaced
    let seat_w = mix(0.4, 0.24, up);
    let jx = m.x / seat_w + hash2(vec2<f32>(ri, 3.0)) * 7.0;
    var paint = stone * (0.55 + 0.1 * noise2(m * 2.0));
    for (var k = -1; k <= 1; k = k + 1) {
      let si = floor(jx) + f32(k);
      let h = hash2(vec2<f32>(si, ri));
      let h2 = hash2(vec2<f32>(si + 0.5, ri * 1.3));
      if (h < 0.1) { continue; }
      let cx = si + 0.5 + (h2 - 0.5) * 0.5;
      let dx = jx - cx;
      let kinds = array<vec3<f32>, 5>(
        vec3<f32>(0.25, 0.22, 0.2), vec3<f32>(0.75, 0.3, 0.26), vec3<f32>(0.86, 0.83, 0.75),
        vec3<f32>(0.34, 0.42, 0.66), vec3<f32>(0.5, 0.42, 0.32));
      let cloth = kinds[u32(h * 4.99)];
      let body = length(vec2<f32>(dx * 1.25, (fr - 0.12) * 1.2 / 0.75));
      let head = length(vec2<f32>(dx * 1.1, (fr - 0.68 - 0.08 * h2) * 1.25));
      paint = mix(paint, cloth * (0.8 + 0.25 * h2), smoothstep(0.7, 0.4, body));
      paint = mix(paint, vec3<f32>(0.78, 0.6, 0.5) * (0.85 + 0.2 * h), smoothstep(0.3, 0.16, head));
    }
    // the painter kept the stands quiet behind the players: the crowd's colours pulled together
    c = mix(paint, vec3<f32>(0.42, 0.37, 0.33), 0.5) * 0.78;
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
  let still = u.p1.z;
  let e = u.p0.w;
  let s = max(u.scale, 1.0);
  // the film in the gate: a little shift and turn this frame
  let c0 = size * 0.5;
  let q = px - c0;
  let r = u.p0.z;
  let qs = vec2<f32>(cos(r) * q.x + sin(r) * q.y, -sin(r) * q.x + cos(r) * q.y) + c0 - u.p0.xy;
  let m = vec2<f32>((qs.x - u.center.x) / s, (u.center.y - qs.y) / s);
  let doll = textureSample(tex, samp, qs / size);
  var col = flat(m, ppp, s) * (1.0 - doll.a) + doll.rgb;
  // the studio's light: brighter high and to the left, where the glass roof lets in most
  let uv = px / size;
  let lamp = 1.04 - 0.16 * length((uv - vec2<f32>(0.32, 0.25)) * vec2<f32>(0.9, 0.6));
  var lum = ortho(col) * lamp;
  // the exposure, and the stock's curve: a toe in the shadows, the highlights soon blocked
  lum = clamp(lum * u.p1.x * 1.1, 0.0, 1.0);
  lum = 1.0 - sq(1.0 - lum);
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.6);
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
  // a scratch down the print that stays a few seconds, wandering a little
  let sk = floor(e / 40.0);
  let sx = hash2(vec2<f32>(sk, 1.1)) * size.x + sin(e * 0.3) * 2.0 * ppp;
  let scratch = clamp(1.0 - abs(px.x - sx) / (0.6 * ppp), 0.0, 1.0) * select(0.0, 1.0, hash2(vec2<f32>(sk, 2.2)) > 0.6) * (1.0 - still);
  lum = mix(lum, 0.95, scratch * 0.5);
  // the projector's fall-off at the corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.35;
  lum = lum * (1.0 - 0.38 * vig * vig * vig);
  // the tint bath: the dye takes in the clear parts of the print, so the lights go amber, the blacks stay
  let tint = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(1.0, 0.78, 0.42), u.p1.w);
  let deep = vec3<f32>(0.05, 0.035, 0.025);
  let out = deep + (tint - deep) * lum;
  return vec4<f32>(out, 1.0);
}
