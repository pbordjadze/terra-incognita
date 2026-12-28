// The dish on the projector's stage: water dyed with food colouring between clock glasses, the lamp's light
// filtered through it (`field`: blue, rose, amber, milk a cell), and the reef's ink under it.
// p0: the twilight left, the moon (0..1), the moon's place across (0..1), pixels a point.
// p1: seconds (stood still with Reduce Motion), motion (0/1), the surface (fraction from the top), spare.

fn bed(x: f32) -> f32 {
  return 0.875 + 0.014 * sin(x * 7.1 + 0.6) + 0.009 * sin(x * 17.3 + 2.0);
}

// the far reef's line (reef.rs `back_bed`), with coral heads, boulders, rising over it
fn back_reef(x: f32) -> f32 {
  var top = 0.76 + 0.016 * sin(x * 5.3 + 1.1) + 0.009 * sin(x * 13.7 + 0.3) + 0.004;
  for (var k = 0; k < 16; k = k + 1) {
    let fk = f32(k);
    let c = (fk + hash2(vec2<f32>(fk, 1.0))) / 16.0;
    let w = 0.02 + 0.035 * hash2(vec2<f32>(fk, 2.0));
    let h = 0.008 + 0.022 * hash2(vec2<f32>(fk, 3.0));
    let q = (x - c) / w;
    top = min(top, 0.76 + 0.016 * sin(c * 5.3 + 1.1) + 0.009 * sin(c * 13.7 + 0.3) - h * sqrt(max(0.0, 1.0 - q * q)));
  }
  return top;
}

fn absorb(d: vec4<f32>) -> vec3<f32> {
  let blue = vec3<f32>(1.25, 0.62, 0.10);
  let rose = vec3<f32>(0.04, 0.95, 0.42);
  let amber = vec3<f32>(0.02, 0.38, 1.15);
  return exp(-(d.x * blue + d.y * rose + d.z * amber));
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
  // the lamp: the condenser's hot middle, falling off to the edges
  let c = (uv - vec2<f32>(0.5, 0.45)) * vec2<f32>(1.0, aspect * 0.55);
  let lamp = vec3<f32>(1.0, 0.95, 0.84) * (1.12 - dot(c, c) * 0.9) * (0.78 + 0.3 * sun);
  let d = fld(uv * u.grid);
  var col = lamp * absorb(d);
  // the liquids don't mix: where one colour gives way to the next, a dark line of meniscus
  let edge_b = abs(d.x - 1.9) / max(fwidth(d.x), 1e-4) / k;
  col = col * (1.0 - 0.08 * exp(-edge_b * edge_b * 0.6));
  // the sperm's milk clouds the water near the surface
  col = mix(col, lamp * vec3<f32>(0.85, 0.82, 1.0) * 0.6, clamp(d.w * 0.22, 0.0, 0.4));
  // the lamp's heat boils the dye a little: cells of light that pulse
  let boil = noise2(px / (26.0 * k) + vec2<f32>(t * 0.13, -t * 0.21)) - 0.5;
  col = col * (1.0 + boil * 0.07 * u.p1.y);
  // above the surface line: its underside, a moving mirror, brighter, with the sunset or the moon in it
  if (uv.y < s) {
    let w = vec2<f32>(uv.x * 9.0 + t * 0.05, (s - uv.y) * 70.0 / (0.3 + (s - uv.y) * 12.0) - t * 0.4);
    let rip = noise2(w) * 0.6 + noise2(w * 2.3 + 5.0) * 0.4;
    let glass = 1.05 + 0.18 * rip * (1.0 - uv.y / s);
    col = col * glass + vec3<f32>(1.0, 0.55, 0.3) * sun * 0.18 * (1.0 - uv.y / s);
  }
  // the surface seen from under it: a soft bright seam
  let line = (uv.y - s) * u.size.y / k;
  col = col + lamp * vec3<f32>(0.7, 0.75, 0.9) * 0.22 * exp(-line * line * 0.08) - col * 0.25 * exp(-(line - 4.0) * (line - 4.0) * 0.1);
  // the moon: a second projector's clear spot over the dish, and its light let down through the water
  if (moon > 0.0) {
    let m = (vec2<f32>(uv.x - mx, (uv.y - s * 0.55) * aspect));
    let r = length(m);
    let disc = smoothstep(0.052, 0.04, r);
    let halo = exp(-r * r / 0.012);
    col = col + vec3<f32>(0.85, 0.9, 1.0) * moon * (disc * 0.8 + halo * 0.25);
    if (uv.y > s) {
      let dx = (uv.x - mx) / max(uv.y - s * 0.55, 0.05);
      let shafts = noise2(vec2<f32>(dx * 9.0, t * 0.15)) * noise2(vec2<f32>(dx * 23.0 + 4.0, t * 0.11));
      let fall = exp(-(uv.y - s) * 2.6) * exp(-dx * dx * 1.6);
      col = col + vec3<f32>(0.55, 0.65, 0.85) * moon * shafts * fall * 0.32;
    }
  }
  // the far reef, ink thinned with water; then the near bed, ink full strength
  let far = back_reef(uv.x) - noise2(vec2<f32>(uv.x * 220.0, 3.0)) * 0.002;
  let far_a = smoothstep(far - 1.5 * k / u.size.y, far + 1.5 * k / u.size.y, uv.y);
  col = mix(col, col * vec3<f32>(0.28, 0.3, 0.45), far_a * 0.78);
  let near = bed(uv.x) - noise2(vec2<f32>(uv.x * 40.0, 7.0)) * 0.007 - noise2(vec2<f32>(uv.x * 160.0, 9.0)) * 0.003;
  let near_a = smoothstep(near - 1.2 * k / u.size.y, near + 1.2 * k / u.size.y, uv.y);
  let grit = 0.6 + 0.4 * noise2(px / (3.0 * k));
  let lumps = smoothstep(0.45, 0.7, noise2(px / (14.0 * k)) * 0.6 + noise2(px / (5.0 * k)) * 0.4);
  col = mix(col, vec3<f32>(0.035, 0.038, 0.085) * grit * (0.8 + 0.5 * lumps) + col * 0.05, near_a);
  return vec4<f32>(max(col, vec3<f32>(0.0)), 1.0);
}
