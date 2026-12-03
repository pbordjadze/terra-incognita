// The clay surface under the camera's lights (toy-kit's backdrop prelude; `fld` and GRID from surface.rs). The grid: rgb the clay's colour,
// a how thick it lies. Lit as a clay painting is shot: one warm key light from high on the left, raking
// across the surface so every ridge of a thumb's press and every rim pushed up by a smear throws its shadow
// and catches a little oily shine; the clay's own grain beneath. Each film frame the lamp's light shifts a
// touch, as a long shoot's lamps and exposures do.
// p0: the surface's left and top on the screen (px), px a cell, the film frame. p1: pixels a point.

fn clay(cell: vec2<f32>) -> vec4<f32> { return fld(clamp(cell, vec2<f32>(0.5), GRID - vec2<f32>(0.5))); }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let k = u.p0.z;
  let cell = (px - u.p0.xy) / k;
  let c = clay(cell);
  // the height's slope, read a cell either side; the clay's grain added at the pixel's own scale
  let e = 0.75;
  let hx = clay(cell + vec2<f32>(e, 0.0)).a - clay(cell - vec2<f32>(e, 0.0)).a;
  let hy = clay(cell + vec2<f32>(0.0, e)).a - clay(cell - vec2<f32>(0.0, e)).a;
  let g = px / max(u.p1.x, 1.0);
  let gx = noise2(g * 0.9) - noise2(g * 0.9 + vec2<f32>(0.7, 0.0));
  let gy = noise2(g * 0.9) - noise2(g * 0.9 + vec2<f32>(0.0, 0.7));
  let relief = 1.15;
  let n = normalize(vec3<f32>(-(hx * relief + gx * 0.18), -(hy * relief + gy * 0.18), 1.0));
  // the key light high on the left, a little toward the camera; a cool fill from the right
  let frame = u.p0.w;
  let sway = (hash2(vec2<f32>(frame, 3.0)) - 0.5) * 0.04;
  let l = normalize(vec3<f32>(-0.55 + sway, -0.65, 0.55));
  let diff = max(dot(n, l), 0.0);
  let fill = max(dot(n, normalize(vec3<f32>(0.6, 0.2, 0.8))), 0.0);
  let h = normalize(l + vec3<f32>(0.0, 0.0, 1.0));
  let shine = pow(max(dot(n, h), 0.0), 28.0) * (0.12 + 0.1 * clamp(c.a - 0.8, 0.0, 1.0));
  let speck = (hash2(floor(g * 1.3)) - 0.5) * 0.035;
  var col = c.rgb * (0.38 + 0.72 * diff + 0.12 * fill) + vec3<f32>(shine) * vec3<f32>(1.0, 0.96, 0.88) + vec3<f32>(speck);
  // the lamp is warm; the corners fall off; the exposure breathes from frame to frame
  col *= vec3<f32>(1.04, 1.0, 0.94);
  let uv = px / u.size - vec2<f32>(0.5);
  col *= 1.0 - 0.32 * dot(uv, uv) * 2.0;
  col *= 1.0 + (hash2(vec2<f32>(frame, 11.0)) - 0.5) * 0.03;
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
