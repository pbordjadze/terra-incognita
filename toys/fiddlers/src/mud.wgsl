// The mud at East Point at low tide, as it stands in front of the camera (toy_kit::backdrop): grey-brown
// estuarine mud, its fine relief lit by a low sun, the film of diatoms gold-green in the hollows, sky in the
// standing pools, and the tide coming back over it. In points: `world`. u.p0: the water's level (0 out ..
// 1 covered), a carapace width (points), the seed, the scene's clock. Every value here is the scene's own
// colour; the three filters and the film are separation.rs's and print.wgsl's.

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5;
  var s = 0.0;
  var q = p;
  for (var i = 0; i < 4; i = i + 1) {
    s = s + a * noise2(q);
    q = q * 2.07 + vec2<f32>(1.7, 9.2);
    a = a * 0.5;
  }
  return s;
}

// The relief: broad hollows, and the fine lumps and pocks the crabs' feet and the last tide left.
fn relief(w: vec2<f32>, k: f32) -> vec2<f32> {
  let big = fbm(w / (5.5 * k) + vec2<f32>(u.p0.z, 3.1));
  let fine = noise2(w / (0.32 * k)) * 0.5 + noise2(w / (0.13 * k)) * 0.25;
  return vec2<f32>(big, fine);
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = max(u.p0.y, 1.0);
  let tide = clamp(u.p0.x, 0.0, 1.0);
  let time = u.p0.w;
  let e = 0.06 * k;
  let r0 = relief(world, k);
  let rx = relief(world + vec2<f32>(e, 0.0), k);
  let ry = relief(world + vec2<f32>(0.0, e), k);
  let hgt = r0.x + r0.y * 0.04;
  let gx = (rx.x + rx.y * 0.04) - hgt;
  let gy = (ry.x + ry.y * 0.04) - hgt;
  let n = normalize(vec3<f32>(-gx * 9.0, -gy * 9.0, 1.0));
  // the sun low in the north-west of the screen, the shadows falling toward the bottom right
  let sun = normalize(vec3<f32>(-0.62, -0.43, 0.66));
  let lit = clamp(dot(n, sun), 0.0, 1.0);
  let tone = fbm(world / (2.2 * k) + vec2<f32>(7.0, u.p0.z));
  var col = mix(vec3<f32>(0.25, 0.22, 0.185), vec3<f32>(0.47, 0.41, 0.33), smoothstep(0.25, 0.75, r0.x * 0.7 + tone * 0.3));
  // drier, paler crust on the high ground; dark and glossy where it is still wet
  col = mix(col, vec3<f32>(0.55, 0.5, 0.42), smoothstep(0.62, 0.8, r0.x) * 0.5);
  col = col * (0.62 + 0.62 * lit);
  // diatoms in the low wet places
  let low = (1.0 - smoothstep(0.3, 0.48, r0.x));
  col = mix(col, vec3<f32>(0.42, 0.4, 0.22), low * 0.45);
  // shell grit
  let gc = world / (0.09 * k);
  let g = hash2(floor(gc));
  let gd = length(fract(gc) - vec2<f32>(0.5));
  col = mix(col, vec3<f32>(0.74, 0.7, 0.62), step(0.975, g) * (1.0 - smoothstep(0.18, 0.32, gd)) * 0.55);
  // wet: the sky caught where the mud faces it
  let wet = pow(clamp(n.z, 0.0, 1.0), 40.0) * 0.12;
  col = col + vec3<f32>(0.75, 0.8, 0.85) * wet;
  // the water: pools in the hollows at first, rising until it covers everything
  let level = mix(0.3, 1.05, tide);
  let depth = level - r0.x;
  if (depth > 0.0) {
    // wavelets running before the breeze, long and low, their crests catching the sky; the sky's clouds
    // drifting in the water's face
    let q = world / (0.42 * k);
    let ph = dot(q, vec2<f32>(0.8, 0.6)) + noise2(q * 0.25) * 2.4 - time * 2.2;
    let ph2 = dot(q, vec2<f32>(-0.45, 0.89)) * 0.7 + noise2(q * 0.3 + vec2<f32>(5.0, 1.0)) * 2.0 - time * 1.5;
    let rip = sin(ph) * 0.6 + sin(ph2) * 0.4;
    let cloud = fbm(world / (9.0 * k) + vec2<f32>(time * 0.03, 1.3));
    let sky = mix(vec3<f32>(0.6, 0.68, 0.76), vec3<f32>(0.84, 0.86, 0.88), smoothstep(0.35, 0.7, cloud));
    let clear = smoothstep(0.0, 0.12, depth);
    // shallow and clear: the mud seen through it, darker, deeper further out; the sky on its face
    let under = col * mix(vec3<f32>(0.68, 0.7, 0.68), vec3<f32>(0.42, 0.48, 0.5), smoothstep(0.05, 0.5, depth));
    let face = 0.3 + 0.12 * rip;
    let glint = smoothstep(0.72, 1.0, rip) * 0.22;
    let water = mix(under, sky, clamp(face, 0.0, 1.0)) + vec3<f32>(glint);
    col = mix(col, water, clear);
    // the edge of the water, a thin bright line
    col = col + vec3<f32>(0.1) * (1.0 - smoothstep(0.0, 0.015, abs(depth - 0.006))) * (1.0 - tide);
  }
  return vec4<f32>(col, 1.0);
}
