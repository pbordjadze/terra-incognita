// The dish on the projector's stage: water dyed with food colouring between clock glasses, the lamp's light
// filtered through it (`field`: the water's cyan, magenta, yellow and milk, then the oil's amount and dye, side
// by side), and the reef's ink under it.
// p0: the twilight left, the moon (0..1), the moon's place across (0..1), pixels a point.
// p1: seconds (stood still with Reduce Motion), motion (0/1), the surface (fraction from the top), spare.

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

// the two liquids, side by side in the field: water (cyan, magenta, yellow, milk), then oil (amount, its dye)
fn water_at(cell: vec2<f32>) -> vec4<f32> {
  let n = u.grid.x * 0.5;
  return fld(vec2<f32>(clamp(cell.x, 0.5, n - 0.5), cell.y));
}
fn oil_at(cell: vec2<f32>) -> vec4<f32> {
  let n = u.grid.x * 0.5;
  return fld(vec2<f32>(clamp(cell.x, 0.5, n - 0.5) + n, cell.y));
}

// the sky's own glass above the surface: at dusk orange at the waterline, rose, then violet; at night indigo
fn sky(y: f32, sun: f32) -> vec3<f32> {
  let up = clamp(y, 0.0, 1.0);
  let dusk = vec3<f32>(0.4 * up * up, 0.35 + 1.3 * up, 1.8 * pow(1.0 - up, 1.4));
  let night = vec3<f32>(1.5 + 0.4 * up, 1.05, 0.04);
  return mix(night, dusk, sun);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let sun = u.p0.x;
  let moon = u.p0.y;
  let mx = u.p0.z;
  let k = u.p0.w;
  let t = u.p1.x;
  let s = u.p1.z;
  let aspect = u.size.y / u.size.x;
  let grid = vec2<f32>(u.grid.x * 0.5, u.grid.y);
  let cell = uv * grid;
  // the lamp: the condenser's hot middle, falling off to the edges
  let c = (uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, aspect * 0.55);
  let lamp = vec3<f32>(1.0, 0.96, 0.88) * (1.14 - dot(c, c) * 0.8) * (0.86 + 0.2 * sun);
  // the oil: its edge held hard by its surface tension, a lens that bends what is under it
  let o = oil_at(cell);
  let ox = oil_at(cell + vec2<f32>(1.0, 0.0)).x - oil_at(cell - vec2<f32>(1.0, 0.0)).x;
  let oy = oil_at(cell + vec2<f32>(0.0, 1.0)).x - oil_at(cell - vec2<f32>(0.0, 1.0)).x;
  let w = max(fwidth(o.x), 1e-4);
  let m = smoothstep(0.45 - w, 0.45 + w, o.x);
  let d = water_at(cell - vec2<f32>(ox, oy) * 0.9 * m);
  var col: vec3<f32>;
  if (uv.y < s) {
    col = lamp * absorb(sky((s - uv.y) / s, sun));
    // the glass moves a little where the sky's dye boils
    let rip = noise2(vec2<f32>(uv.x * 7.0 + t * 0.04, uv.y * 18.0 - t * 0.2));
    col = col * (0.95 + 0.1 * rip);
  } else {
    // where the oil is, the water's dye is pushed aside
    col = lamp * absorb(d.xyz * (1.0 - 0.88 * m));
    // the sperm's milk clouds the water near the surface
    col = mix(col, lamp * vec3<f32>(0.9, 0.88, 1.0) * 0.75, clamp(d.w * 0.22, 0.0, 0.45));
    let tint = o.yzw / max(o.x, 0.05);
    col = col * absorb(tint * m * 1.1);
    // the lens: brighter where the drop is thick, a dark meniscus round its edge
    let edge = (o.x - 0.45) / w / k;
    col = col * (1.0 + m * clamp(o.x - 0.5, 0.0, 0.6) * 0.55) * (1.0 - 0.6 * exp(-edge * edge * 0.35));
  }
  // the lamp's heat boils the dye a little: cells of light that pulse
  let boil = noise2(px / (26.0 * k) + vec2<f32>(t * 0.13, -t * 0.21)) - 0.5;
  col = col * (1.0 + boil * 0.06 * u.p1.y);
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
  col = mix(col, col * vec3<f32>(0.3, 0.32, 0.48), far_a * 0.7);
  let near = bed(uv.x) - noise2(vec2<f32>(uv.x * 40.0, 7.0)) * 0.007 - noise2(vec2<f32>(uv.x * 160.0, 9.0)) * 0.003;
  let near_a = smoothstep(near - 1.2 * k / u.size.y, near + 1.2 * k / u.size.y, uv.y);
  let grit = 0.6 + 0.4 * noise2(px / (3.0 * k));
  let lumps = smoothstep(0.45, 0.7, noise2(px / (14.0 * k)) * 0.6 + noise2(px / (5.0 * k)) * 0.4);
  let sand = col * vec3<f32>(0.36, 0.38, 0.5) * grit * (1.0 - 0.4 * lumps);
  col = mix(col, sand, near_a);
  return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
