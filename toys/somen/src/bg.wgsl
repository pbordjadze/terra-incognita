// The background painting, done once: Takachiho's gorge in poster colour on paper, as the background
// artists painted a black-and-white film's grounds in colour (SOURCES.md). The walls are columns of
// volcanic rock under the woods on the rims, Manai Falls drops from the left rim into the green river where
// a rowboat sits, and nearer, the bank behind the guests, the terrace's boards and the bench the trays
// stand on; maple branches hang in front at the top. p0: the stage's left (px), its width (px), the height (px).

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.0; var w = 0.5; var q = p;
  for (var i = 0; i < 4; i = i + 1) { a = a + w * noise2(q); q = q * 2.03 + vec2<f32>(5.2, 1.3); w = w * 0.5; }
  return a;
}

// a column face: rock in tall facets, each its own tone, lit on one bevel, dark in the joints between,
// moss in the joints, broken here and there; `far` pales it
fn columns(x: f32, y: f32, freq: f32, lit: f32, far: f32) -> vec3<f32> {
  let w = x * freq + (fbm(vec2<f32>(x * 2.0, y * 1.2)) - 0.5) * 3.0 + y * 2.0 * (fbm(vec2<f32>(x * 3.0, 1.0)) - 0.5);
  let id = floor(w);
  let f = fract(w);
  let tone = 0.55 + 0.3 * hash2(vec2<f32>(id, 3.0));
  let bevel = mix(1.12, 0.78, smoothstep(0.15, 0.85, f)) * mix(1.0, 1.08, lit);
  let joint = smoothstep(0.07, 0.0, f) + smoothstep(0.94, 1.0, f);
  let rough = 0.85 + 0.3 * fbm(vec2<f32>(x * 40.0, y * 25.0));
  let brk = smoothstep(0.02, 0.0, abs(y - (0.1 + 0.3 * hash2(vec2<f32>(id, 9.0)))) - 0.002) * step(0.6, hash2(vec2<f32>(id, 5.0)));
  var c = vec3<f32>(0.58, 0.54, 0.48) * tone * bevel * rough * (1.0 - 0.45 * joint) * (1.0 - 0.4 * brk);
  let moss = smoothstep(0.55, 0.72, fbm(vec2<f32>(x * 11.0, y * 7.0))) * (0.3 + 0.7 * joint);
  c = mix(c, vec3<f32>(0.32, 0.46, 0.22), moss * 0.7);
  // the walls are hung with ferns and shrubs: rock shows between them
  let veg = fbm(vec2<f32>(x * 4.0 + 11.0, y * 5.0));
  let cover = smoothstep(0.52, 0.58, veg + 0.1 * fbm(vec2<f32>(x * 30.0, y * 30.0)));
  let green = mix(vec3<f32>(0.20, 0.34, 0.16), vec3<f32>(0.44, 0.58, 0.28), smoothstep(0.3, 0.8, fbm(vec2<f32>(x * 25.0, y * 22.0))));
  c = mix(c, green, cover);
  return mix(c, vec3<f32>(0.72, 0.78, 0.80), far);
}

// leaves laid as a background painter lays them: a dark ground, then clumps of a lighter green dabbed
// over it, each clump lit on its top
fn leaves(p: vec2<f32>, dark: vec3<f32>, light: vec3<f32>) -> vec3<f32> {
  let q = p * 0.5;
  let clump = noise2(q) * 0.65 + noise2(q * 2.1 + 3.0) * 0.35;
  let lit = smoothstep(0.45, 0.62, clump);
  let top = smoothstep(0.0, 0.5, noise2(q * 2.1 + vec2<f32>(3.0, 2.6)) - noise2(q * 2.1 + vec2<f32>(3.0, 3.4)) + 0.3);
  return mix(dark, light, lit * (0.6 + 0.4 * top));
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let sx = (px.x - u.p0.x) / max(u.p0.y, 1.0);
  let y = px.y / max(u.p0.z, 1.0);
  let paper = 0.97 + 0.03 * noise2(px * 0.5);
  // the sky in the slot between the rims
  var c = mix(vec3<f32>(0.86, 0.91, 0.96), vec3<f32>(0.66, 0.78, 0.90), clamp(y * 8.0, 0.0, 1.0));
  // the far wall, up the gorge: pale with distance
  if (y > 0.05 + 0.02 * fbm(vec2<f32>(sx * 6.0, 0.0))) {
    c = columns(sx + 2.0, y, 24.0, 0.6, 0.6 - y * 0.6);
  }
  // the woods along the far rim
  let far_rim = 0.06 + 0.035 * fbm(vec2<f32>(sx * 7.0, 1.0));
  if (y < far_rim + 0.01 && y > 0.035) { c = leaves(vec2<f32>(sx * 22.0, y * 30.0), vec3<f32>(0.34, 0.48, 0.30), vec3<f32>(0.52, 0.64, 0.40)); }
  // the near walls: left and right, closing in toward the river
  let lw = 0.34 + 0.06 * y + 0.03 * (fbm(vec2<f32>(y * 5.0, 2.0)) - 0.5);
  let rw = 0.70 - 0.04 * y + 0.03 * (fbm(vec2<f32>(y * 5.0, 7.0)) - 0.5);
  let in_wall = (sx < lw || sx > rw) && y < 0.42;
  if (in_wall) {
    var lit = 1.0;
    if (sx > rw) { lit = 0.55; }
    c = columns(sx, y, 10.0, lit, 0.0);
    // the walls darken into the gorge's depth
    c = c * (0.8 + 0.25 * smoothstep(0.42, 0.05, y));
    // the inner edges in shadow
    let edge = min(abs(sx - lw), abs(sx - rw));
    c = c * (0.7 + 0.3 * smoothstep(0.0, 0.05, edge));
  }
  // the woods on the near rims, deep green, hanging over the edges
  let near_rim = 0.07 + 0.06 * fbm(vec2<f32>(sx * 6.0, 4.0));
  let over = select(0.0, 0.05, sx < lw + 0.06 || sx > rw - 0.06);
  if (y < near_rim && (sx < lw + over || sx > rw - over)) {
    c = leaves(vec2<f32>(sx * 28.0, y * 30.0), vec3<f32>(0.20, 0.34, 0.16), vec3<f32>(0.46, 0.60, 0.30));
  }
  // Manai Falls, off the left wall's lip into the river: a white fall with streaks, spray at its foot
  let fx = lw - 0.035;
  let lip = near_rim + 0.01;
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
  // the near bank behind the guests: cedars and bushes
  let bank = 0.44 + 0.03 * fbm(vec2<f32>(sx * 8.0, 9.0));
  if (y > bank && y < 0.7) {
    c = leaves(vec2<f32>(sx * 26.0, y * 34.0), vec3<f32>(0.22, 0.34, 0.17), vec3<f32>(0.40, 0.54, 0.28));
    c = c * (0.85 + 0.15 * smoothstep(bank, bank + 0.03, y));
  }
  // the terrace's boards
  if (y > 0.70) {
    let board = fract(y * 55.0);
    let grain = noise2(vec2<f32>(sx * 2.5, floor(y * 55.0) * 3.1));
    let wood = mix(vec3<f32>(0.60, 0.45, 0.28), vec3<f32>(0.72, 0.57, 0.38), grain);
    c = wood * (1.0 - 0.35 * smoothstep(0.88, 1.0, board));
    c = c * (1.0 - 0.3 * smoothstep(0.72, 0.70, y - 0.01));
  }
  // the bench the trays stand on
  let bench = smoothstep(0.835, 0.84, y) * smoothstep(0.945, 0.94, y);
  if (bench > 0.0) {
    let plank = mix(vec3<f32>(0.36, 0.24, 0.14), vec3<f32>(0.46, 0.33, 0.20), fbm(vec2<f32>(sx * 30.0, y * 3.0)));
    c = mix(c, plank, bench);
    c = c * (1.0 - 0.45 * smoothstep(0.01, 0.0, abs(y - 0.84)));
  }
  // maple branches in front, top corners, leaves against the sky
  let ml = fbm(vec2<f32>(sx * 9.0, y * 9.0));
  let corner = max(smoothstep(0.26, 0.0, length(vec2<f32>(sx + 0.05, y * 2.2))), smoothstep(0.3, 0.0, length(vec2<f32>(sx - 1.05, y * 2.0 + 0.02))));
  if (ml * corner > 0.18) {
    c = mix(vec3<f32>(0.40, 0.52, 0.18), vec3<f32>(0.62, 0.72, 0.30), smoothstep(0.3, 0.6, fbm(vec2<f32>(sx * 30.0, y * 30.0))));
  }
  return vec4<f32>(c * paper, 1.0);
}
