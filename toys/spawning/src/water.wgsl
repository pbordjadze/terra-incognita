// The dish on the projector's stage: water dyed with food colouring between clock glasses, the lamp's light
// filtered through it, drops of dyed oil floating in it (`field`: three grids side by side, the water's
// cyan, magenta, yellow and milk; the oil's distances, cells, to the nearest drop's edge and the next's, and
// the drop's thickness; the oil's dye and its weight), and the reef's ink under it.
// p0: the twilight left, the moon (0..1), the moon's place across (0..1), pixels a point.
// p1: seconds (stood still with Reduce Motion), motion (0/1), the surface (fraction from the top), the dawn
// (0 dusk's colours .. 1 dawn's).
fn bed(x: f32) -> f32 {
  return 0.9 + 0.012 * sin(x * 7.1 + 0.6) + 0.009 * sin(x * 17.3 + 2.0);
}

// the far reef's line (reef.rs `back_bed`), with coral heads, boulders, rising over it
fn back_reef(x: f32) -> f32 {
  var top = 0.785 + 0.016 * sin(x * 5.3 + 1.1) + 0.009 * sin(x * 13.7 + 0.3) + 0.004;
  for (var k = 0; k < 16; k = k + 1) {
    let fk = f32(k);
    let c = (fk + hash2(vec2<f32>(fk, 1.0))) / 16.0;
    let w = 0.02 + 0.035 * hash2(vec2<f32>(fk, 2.0));
    let h = 0.008 + 0.022 * hash2(vec2<f32>(fk, 3.0));
    let q = (x - c) / w;
    top = min(top, 0.785 + 0.016 * sin(c * 5.3 + 1.1) + 0.009 * sin(c * 13.7 + 0.3) - h * sqrt(max(0.0, 1.0 - q * q)));
  }
  return top;
}

// food colouring as subtractive dyes: cyan takes the red, magenta the green, yellow the blue
fn absorb(d: vec3<f32>) -> vec3<f32> {
  let cyan = vec3<f32>(1.3, 0.22, 0.05);
  let magenta = vec3<f32>(0.07, 1.25, 0.22);
  let yellow = vec3<f32>(0.02, 0.1, 1.3);
  return exp(-(d.x * cyan + d.y * magenta + d.z * yellow));
}

// the three grids, side by side in the field
fn grid_at(cell: vec2<f32>, k: f32) -> vec4<f32> {
  let n = u.grid.x / 3.0;
  return fld(vec2<f32>(clamp(cell.x, 0.5, n - 0.5) + n * k, cell.y));
}

// the dye boiling in the lamp's heat: cells of convection, the dye gathered thicker at their walls; the
// distance to the nearest cell's middle and how far inside its walls (0 on a wall)
fn boil_cells(p: vec2<f32>, t: f32) -> vec2<f32> {
  let i = floor(p);
  let f = fract(p);
  var d1 = 8.0;
  var d2 = 8.0;
  for (var y = -1; y <= 1; y = y + 1) {
    for (var x = -1; x <= 1; x = x + 1) {
      let o = vec2<f32>(f32(x), f32(y));
      let h = vec2<f32>(hash2(i + o), hash2(i + o + vec2<f32>(17.3, 5.1)));
      let at = o + 0.5 + 0.38 * sin(vec2<f32>(t * 0.21, t * 0.17) + 6.2832 * h);
      let d = length(at - f);
      if (d < d1) {
        d2 = d1;
        d1 = d;
      } else if (d < d2) {
        d2 = d;
      }
    }
  }
  return vec2<f32>(d1, d2 - d1);
}

// the sky's own glass above the surface: at dusk orange at the waterline, rose, then violet; at dawn pale
// gold under a pale blue; at night indigo. The light through it, the glasses dissolved one into the next as
// a second projector's are (their light mixed, not their dyes, which would muddy to brown between them)
fn sky(y: f32, sun: f32, dawn: f32) -> vec3<f32> {
  let up = clamp(y, 0.0, 1.0);
  let dusk = vec3<f32>(0.4 * up * up, 0.35 + 1.3 * up, 1.8 * pow(1.0 - up, 1.4));
  let day = vec3<f32>(0.25 + 0.7 * up, 0.12 + 0.1 * up, 0.75 * (1.0 - up) * (1.0 - up));
  let night = vec3<f32>(1.5 + 0.4 * up, 1.05, 0.04);
  return mix(absorb(night), mix(absorb(dusk), absorb(day), dawn), sun);
}

// the oil over the water: the water's dye pushed aside where a drop is (a film of it left), the drop's own
// dye, thicker in its middle, which is a lens and gathers the lamp; a fine meniscus at its edge (the light
// bent away outside it, gathered just inside), and a finer one where two drops press together
fn oiled(col_w: vec3<f32>, lamp: vec3<f32>, d: vec3<f32>, g: vec4<f32>, ink: vec4<f32>, ppc: f32, k: f32) -> vec3<f32> {
  let e = g.x * ppc / k;
  let m = smoothstep(-0.7, 0.7, e);
  if (g.x < -1.6) {
    return col_w;
  }
  let tint = ink.xyz / max(ink.w, 1e-3);
  let lens = g.z;
  // (the lens gathers the lamp into its middle; the dye lies deepest toward its rim)
  let inside = lamp * absorb(d * 0.3 + tint * (1.25 - 0.55 * lens)) * (0.92 + 0.5 * lens * lens);
  var col = mix(col_w, inside, m);
  let dark = exp(-(e + 1.0) * (e + 1.0) / 1.2);
  let bright = exp(-(e - 2.2) * (e - 2.2) / 2.5) * m;
  col = col * (1.0 - 0.32 * dark) + lamp * vec3<f32>(1.0, 0.97, 0.9) * 0.16 * bright;
  // the crease between two pressed drops
  let gap = (g.x - g.y) * 0.5 * ppc / k;
  let both = smoothstep(-0.6, 0.6, g.y * ppc / k);
  col = col * (1.0 - 0.28 * both * exp(-gap * gap / 0.8));
  return col;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let sun = u.p0.x;
  let moon = u.p0.y;
  let mx = u.p0.z;
  let k = u.p0.w;
  let t = u.p1.x;
  let s = u.p1.z;
  let dawn = u.p1.w;
  let aspect = u.size.y / u.size.x;
  let grid = vec2<f32>(u.grid.x / 3.0, u.grid.y);
  let cell = uv * grid;
  let ppc = u.size.x / grid.x;
  // the lamp: the condenser's hot middle, falling off to the edges
  let c = (uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, aspect * 0.55);
  let lamp = vec3<f32>(1.0, 0.96, 0.88) * (1.14 - dot(c, c) * 0.8) * (0.86 + 0.2 * sun);
  let g = grid_at(cell, 1.0);
  let ink = grid_at(cell, 2.0);
  // (the water under a drop's edge, seen bent a little through it)
  let gx = grid_at(cell + vec2<f32>(1.0, 0.0), 1.0).x - grid_at(cell - vec2<f32>(1.0, 0.0), 1.0).x;
  let gy = grid_at(cell + vec2<f32>(0.0, 1.0), 1.0).x - grid_at(cell - vec2<f32>(0.0, 1.0), 1.0).x;
  let bend = select(vec2<f32>(0.0), vec2<f32>(gx, gy) * 0.35, g.x > -1.0 && g.x < 1.5);
  let d = grid_at(cell - bend, 0.0);
  var col: vec3<f32>;
  if (uv.y < s) {
    col = lamp * sky((s - uv.y) / s, sun, dawn);
    // the glass moves a little where the sky's dye boils
    let rip = noise2(vec2<f32>(uv.x * 7.0 + t * 0.04, uv.y * 18.0 - t * 0.2));
    col = col * (0.95 + 0.1 * rip);
  } else {
    // the dye boiling: thicker at the cells' walls, which drift
    let q = px / (64.0 * k);
    let warp = vec2<f32>(noise2(q * 1.7 + vec2<f32>(t * 0.05, 0.0)), noise2(q * 1.7 + vec2<f32>(5.2, t * 0.04))) - 0.5;
    let bc = boil_cells(q + warp * 0.9 + vec2<f32>(0.0, t * 0.02), t * u.p1.y);
    let wall = 1.0 - smoothstep(0.0, 0.5, bc.y);
    let thick = 0.95 + 0.11 * wall * wall;
    var col_w = lamp * absorb(d.xyz * thick);
    // the sperm's milk clouds the water near the surface
    col_w = mix(col_w, lamp * vec3<f32>(0.9, 0.88, 1.0) * 0.75, clamp(d.w * 0.22, 0.0, 0.45));
    col = oiled(col_w, lamp, d.xyz, g, ink, ppc, k);
  }
  // the lamp's heat shimmers in the dye a little
  let boil = noise2(px / (26.0 * k) + vec2<f32>(t * 0.13, -t * 0.21)) - 0.5;
  col = col * (1.0 + boil * 0.05 * u.p1.y);
  // the surface seen from under it: a soft bright seam
  let line = (uv.y - s) * u.size.y / k;
  col = col + lamp * vec3<f32>(0.75, 0.75, 0.9) * 0.3 * exp(-line * line * 0.08) - col * 0.2 * exp(-(line - 4.0) * (line - 4.0) * 0.1);
  // the moon: a second projector's clear spot over the dish, and its light let down through the water
  if (moon > 0.0) {
    let mm = (vec2<f32>(uv.x - mx, (uv.y - s * 0.5) * aspect));
    let r = length(mm);
    let disc = smoothstep(0.052, 0.04, r);
    let halo = exp(-r * r / 0.012);
    col = col + vec3<f32>(0.85, 0.9, 1.0) * moon * (disc * 0.8 + halo * 0.25);
    if (uv.y > s) {
      let dx = (uv.x - mx) / max(uv.y - s * 0.5, 0.05);
      let shafts = noise2(vec2<f32>(dx * 9.0, t * 0.15)) * noise2(vec2<f32>(dx * 23.0 + 4.0, t * 0.11));
      let fall = exp(-(uv.y - s) * 2.6) * exp(-dx * dx * 1.6);
      col = col + vec3<f32>(0.55, 0.65, 0.85) * moon * shafts * fall * 0.32;
    }
  }
  // the far reef, ink thinned with water; then the near bed, ink thinner still, the dye showing through
  let far = back_reef(uv.x) - noise2(vec2<f32>(uv.x * 220.0, 3.0)) * 0.002;
  let far_a = smoothstep(far - 1.5 * k / u.size.y, far + 1.5 * k / u.size.y, uv.y);
  col = mix(col, col * vec3<f32>(0.5, 0.52, 0.66), far_a * 0.6);
  let near = bed(uv.x) - noise2(vec2<f32>(uv.x * 40.0, 7.0)) * 0.007 - noise2(vec2<f32>(uv.x * 160.0, 9.0)) * 0.003;
  let near_a = smoothstep(near - 1.2 * k / u.size.y, near + 1.2 * k / u.size.y, uv.y);
  let grit = 0.6 + 0.4 * noise2(px / (3.0 * k));
  let lumps = smoothstep(0.45, 0.7, noise2(px / (14.0 * k)) * 0.6 + noise2(px / (5.0 * k)) * 0.4);
  // (pale coral sand, the lamp's light through little ink, so the floor is a lit ground, not a dark band)
  let sand = col * vec3<f32>(0.85, 0.83, 0.82) * grit * (1.0 - 0.25 * lumps) + lamp * vec3<f32>(0.2, 0.17, 0.13) * grit * (1.0 - 0.4 * lumps);
  col = mix(col, sand, near_a);
  return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
