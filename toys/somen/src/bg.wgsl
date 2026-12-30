// The background painting, done once: Takachiho's gorge in poster colour on paper, as the background
// artists painted a black-and-white film's grounds in colour (SOURCES.md). The walls are columns of
// volcanic rock under the woods on the rims, Manai Falls drops from the left rim into the green river where
// a rowboat sits, and nearer, the bank behind the guests, the terrace's boards the trays
// stand on. p0: the stage's left (px), its width (px), the height (px).

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.0; var w = 0.5; var q = p;
  for (var i = 0; i < 4; i = i + 1) { a = a + w * noise2(q); q = q * 2.03 + vec2<f32>(5.2, 1.3); w = w * 0.5; }
  return a;
}

// a wall of basalt columns as a background painter lays them: each column a prism, its lit face, its front
// and its shadowed face in three soft tones, cracked across here and there, moss in the joints, ferns hung
// over it; `far` hazes it with distance
fn columns(x: f32, y: f32, freq: f32, lit: f32, far: f32) -> vec3<f32> {
  let w = x * freq + (fbm(vec2<f32>(x * 2.0, y * 1.2)) - 0.5) * 1.6 + y * 1.2 * (fbm(vec2<f32>(x * 3.0, 1.0)) - 0.5);
  let id = floor(w);
  let f = fract(w);
  let tone = 0.85 + 0.25 * hash2(vec2<f32>(id, 3.0));
  // three faces of the prism: lit, front, shadow
  let face = mix(mix(1.14, 0.96, smoothstep(0.18, 0.36, f)), 0.76, smoothstep(0.62, 0.8, f));
  let joint = smoothstep(0.05, 0.0, f) + smoothstep(0.95, 1.0, f);
  let brush = 0.9 + 0.2 * fbm(vec2<f32>(x * freq * 2.0, y * 14.0));
  var c = vec3<f32>(0.40, 0.37, 0.34) * tone * face * brush * mix(0.9, 1.08, lit) * (1.0 - 0.6 * joint);
  // cracks across a column, every so often
  let cy = y * (9.0 + 5.0 * hash2(vec2<f32>(id, 7.0))) + hash2(vec2<f32>(id, 8.0)) * 4.0;
  let crack = smoothstep(0.03, 0.0, abs(fract(cy + 0.3 * (f - 0.5)) - 0.5) - 0.47) * step(0.82, hash2(vec2<f32>(id, floor(cy))));
  c = c * (1.0 - 0.3 * crack);
  let moss = smoothstep(0.55, 0.70, fbm(vec2<f32>(x * 11.0, y * 7.0))) * (0.35 + 0.65 * joint);
  c = mix(c, vec3<f32>(0.30, 0.44, 0.20), moss * 0.6);
  // ferns and shrubs hung on the walls: rock shows between them
  let veg = fbm(vec2<f32>(x * 4.0 + 11.0, y * 5.0));
  let cover = smoothstep(0.56, 0.62, veg + 0.12 * fbm(vec2<f32>(x * 30.0, y * 30.0)));
  let green = mix(vec3<f32>(0.18, 0.30, 0.14), vec3<f32>(0.42, 0.56, 0.26), smoothstep(0.3, 0.8, fbm(vec2<f32>(x * 25.0, y * 22.0))));
  c = mix(c, green, cover);
  return mix(c, vec3<f32>(0.80, 0.84, 0.86), far);
}

// where each wood grows, on the paper (x across the stage, y down it): the far rim's, the near rims'
// over the walls' lips, and the near bank's
fn far_rim(x: f32) -> f32 { return 0.06 + 0.035 * fbm(vec2<f32>(x * 7.0, 1.0)); }
fn near_rim(x: f32) -> f32 { return 0.07 + 0.06 * fbm(vec2<f32>(x * 6.0, 4.0)); }
fn left_wall(y: f32) -> f32 { return 0.34 + 0.06 * y + 0.03 * (fbm(vec2<f32>(y * 5.0, 2.0)) - 0.5); }
fn right_wall(y: f32) -> f32 { return 0.70 - 0.04 * y + 0.03 * (fbm(vec2<f32>(y * 5.0, 7.0)) - 0.5); }
fn bank_top(x: f32) -> f32 { return 0.44 + 0.03 * fbm(vec2<f32>(x * 8.0, 9.0)); }
fn grows(wood: i32, at: vec2<f32>) -> bool {
  if (wood == 1) { return at.y < far_rim(at.x) + 0.015 && at.y > 0.01; }
  if (wood == 2) { return at.y < near_rim(at.x) && (at.x < left_wall(at.y) + 0.05 || at.x > right_wall(at.y) - 0.05); }
  return at.y > bank_top(at.x);
}

// leaves laid as a background painter lays them: a dark ground, then round crowns of foliage brushed over
// it one by one, the nearer (lower) over the farther, each lit on its upper left and shadowed under, then
// a few leaves dabbed with the brush's tip on the lit sides. A crown is laid only where its wood grows
// (`grows`, judged at its centre), so a wood's edge is its crowns' outline, not a ruled line; the alpha
// says whether one was laid. `scale` takes the paper's x and y to the leaves' p.
fn leaves(p: vec2<f32>, scale: vec2<f32>, dark: vec3<f32>, light: vec3<f32>, wood: i32) -> vec4<f32> {
  let q = p * 0.55;
  let base = floor(q);
  var c = dark * 0.8;
  var best = -1e9;
  for (var j = -1; j <= 1; j = j + 1) {
    for (var i = -1; i <= 1; i = i + 1) {
      let cell = base + vec2<f32>(f32(i), f32(j));
      let o = vec2<f32>(hash2(cell + 1.3), hash2(cell + 2.7));
      let at = cell + o;
      let r = 0.55 + 0.35 * hash2(cell + 4.1);
      let d = q - at;
      let k = length(d * vec2<f32>(1.0, 1.25)) / r;
      // the nearer crown (the lower on the paper) wins where they overlap
      if (k < 1.0 && at.y > best && grows(wood, at / (0.55 * scale))) {
        best = at.y;
        let lit = clamp(0.55 - dot(d / r, vec2<f32>(0.55, 0.75)) * 0.6, 0.0, 1.0);
        let tone = 0.85 + 0.3 * hash2(cell + 6.6);
        c = mix(dark, light, lit) * tone * mix(1.0, 0.75, smoothstep(0.75, 1.0, k));
        let dab = smoothstep(0.62, 0.7, noise2(p * 3.1 + cell * 5.0)) * lit;
        c = mix(c, light * 1.12, dab * 0.6);
      }
    }
  }
  return vec4<f32>(c, step(-1e8, best));
}

// a wood laid over `c`: its crowns wherever they fall, and its dark ground between them `inside` (the
// bank's, so the rims show the cliffs and the sky between their trees)
fn wood(c: vec3<f32>, l: vec4<f32>, inside: bool) -> vec3<f32> {
  if (inside || l.a > 0.5) { return l.rgb; }
  return c;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let sx = (px.x - u.p0.x) / max(u.p0.y, 1.0);
  let y = px.y / max(u.p0.z, 1.0);
  let paper = 0.97 + 0.03 * noise2(px * 0.5);
  // the sky in the slot between the rims
  var c = mix(vec3<f32>(0.86, 0.91, 0.96), vec3<f32>(0.66, 0.78, 0.90), clamp(y * 8.0, 0.0, 1.0));
  // the far wall, up the gorge: pale with distance
  if (y > 0.05 + 0.02 * fbm(vec2<f32>(sx * 6.0, 0.0))) {
    c = columns(sx + 2.0, y, 16.0, 0.6, clamp(0.55 - y * 0.6, 0.25, 0.55));
  }
  // the woods along the far rim
  let fs = vec2<f32>(22.0, 30.0);
  let fl = leaves(vec2<f32>(sx, y) * fs, fs, vec3<f32>(0.34, 0.48, 0.30), vec3<f32>(0.52, 0.64, 0.40), 1);
  c = wood(c, fl, false);
  // the near walls: left and right, closing in toward the river
  let lw = left_wall(y);
  let rw = right_wall(y);
  let in_wall = (sx < lw || sx > rw) && y < 0.42;
  if (in_wall) {
    var lit = 1.0;
    if (sx > rw) { lit = 0.55; }
    c = columns(sx, y, 7.0, lit, 0.0);
    // the walls darken into the gorge's depth
    c = c * (0.62 + 0.22 * smoothstep(0.42, 0.05, y));
    // the inner edges in shadow
    let edge = min(abs(sx - lw), abs(sx - rw));
    c = c * (0.7 + 0.3 * smoothstep(0.0, 0.05, edge));
  }
  // the woods on the near rims, deep green, hanging over the edges
  let ns = vec2<f32>(28.0, 30.0);
  let nl = leaves(vec2<f32>(sx, y) * ns, ns, vec3<f32>(0.20, 0.34, 0.16), vec3<f32>(0.46, 0.60, 0.30), 2);
  c = wood(c, nl, false);
  // Manai Falls, off the left wall's lip into the river: a white fall with streaks, spray at its foot
  let fx = lw - 0.035;
  let lip = near_rim(sx) + 0.01;
  let fw = 0.018 + 0.02 * smoothstep(lip, 0.39, y);
  let fall = smoothstep(fw, fw * 0.6, abs(sx - fx));
  if (y > lip && y < 0.40) {
    let streak = 0.82 + 0.18 * noise2(vec2<f32>(sx * 260.0, y * 14.0));
    c = mix(c, vec3<f32>(0.94, 0.97, 0.99) * streak, fall);
  }
  // the river, deep green, the boat on it, the spray
  let river = smoothstep(0.375, 0.385, y) * smoothstep(0.445, 0.435, y);
  if (river > 0.0) {
    let sheen = smoothstep(0.6, 0.9, noise2(vec2<f32>(sx * 18.0, y * 260.0)));
    var water = mix(vec3<f32>(0.14, 0.38, 0.32), vec3<f32>(0.40, 0.62, 0.55), sheen * 0.6);
    let spray = smoothstep(0.12, 0.0, length(vec2<f32>(sx - fx, (y - 0.39) * 2.0)));
    water = mix(water, vec3<f32>(0.92, 0.96, 0.96), spray * 0.85);
    let boat = smoothstep(0.005, 0.0, abs(y - 0.414) - 0.004) * smoothstep(0.045, 0.038, abs(sx - 0.55));
    let rower = smoothstep(0.009, 0.006, length(vec2<f32>((sx - 0.56) * 1.0, (y - 0.404) * 2.2)));
    water = mix(water, vec3<f32>(0.62, 0.34, 0.20), boat);
    water = mix(water, vec3<f32>(0.85, 0.82, 0.74), rower);
    c = mix(c, water, river);
  }
  // the spray of the falls hanging in the gorge as mist, thickest at their foot, lit
  let mist = smoothstep(0.24, 0.40, y) * smoothstep(0.47, 0.41, y) * (0.35 + 0.65 * fbm(vec2<f32>(sx * 5.0, y * 9.0)));
  let fd = vec2<f32>((sx - fx) * 2.2, (y - 0.395) * 5.0);
  let foot = exp(-dot(fd, fd) * 6.0);
  c = mix(c, vec3<f32>(0.95, 0.97, 0.98), clamp(mist * 0.5 + foot * 0.8, 0.0, 0.9));
  // the near bank behind the guests: cedars and bushes
  let bank = bank_top(sx);
  if (y > bank - 0.04 && y < 0.7) {
    let bs = vec2<f32>(26.0, 34.0);
    let bl = leaves(vec2<f32>(sx, y) * bs, bs, vec3<f32>(0.10, 0.17, 0.09), vec3<f32>(0.26, 0.36, 0.18), 3);
    c = wood(c, bl, y > bank);
    if (y > bank) {
      c = c * (0.85 + 0.15 * smoothstep(bank, bank + 0.03, y));
      // the light through the leaves: small bright gaps, which the lens spreads into rounds
      let gap = smoothstep(0.80, 0.86, noise2(vec2<f32>(sx * 60.0, y * 52.0))) * smoothstep(0.62, 0.48, y);
      c = mix(c, vec3<f32>(0.92, 0.95, 0.90), gap * 0.9);
    }
  }
  // the terrace's boards
  if (y > 0.70) {
    let board = fract(y * 55.0);
    let grain = noise2(vec2<f32>(sx * 2.5, floor(y * 55.0) * 3.1));
    let wood = mix(vec3<f32>(0.60, 0.45, 0.28), vec3<f32>(0.72, 0.57, 0.38), grain);
    c = wood * (1.0 - 0.35 * smoothstep(0.88, 1.0, board));
    c = c * (1.0 - 0.3 * smoothstep(0.72, 0.70, y - 0.01));
  }
  return vec4<f32>(c * paper, 1.0);
}
