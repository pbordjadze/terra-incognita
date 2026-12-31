// The camera on its tripod in front of the canvas: the one painted canvas (`tex`), lit from the side by the
// studio's lamp and photographed between frames with a digital still camera. What comes from the process:
//   the canvas: a cotton duck's weave under the paint, showing where the paint is thin, and the paint's
//     own relief, every stroke's ridge catching the lamp from the upper left (from the colour's slope)
//   the lamp: a warm pool on the canvas, fading to its edges
//   the camera: each photograph a little lighter or darker than the last (p0.x), as a hand-set exposure
//     between frames is; the camera never moves
// p0.y: pixels a point; p0.z: 1 for Reduce Motion (no flicker).

fn lum(c: vec3<f32>) -> f32 { return dot(c, vec3<f32>(0.3, 0.55, 0.15)); }

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.y, 1.0);
  let uv = px / size;
  let c = textureSample(tex, samp, uv).rgb;
  // the paint's relief: its ridges from the slope of its colour, lit from the upper left
  let d = vec2<f32>(1.0, 1.0) / size * ppp * 0.7;
  let lx = lum(textureSample(tex, samp, uv + vec2<f32>(d.x, 0.0)).rgb) - lum(textureSample(tex, samp, uv - vec2<f32>(d.x, 0.0)).rgb);
  let ly = lum(textureSample(tex, samp, uv + vec2<f32>(0.0, d.y)).rgb) - lum(textureSample(tex, samp, uv - vec2<f32>(0.0, d.y)).rgb);
  let relief = clamp(-(lx + ly) * 0.55, -0.12, 0.12);
  // the cotton duck: a plain weave of threads about a third of a millimetre, a point or so on the phone
  let t = px / (ppp * 1.25);
  let warp = 0.5 + 0.5 * sin(t.x * 3.14159) * (0.7 + 0.3 * noise2(t * vec2<f32>(0.05, 0.9)));
  let weft = 0.5 + 0.5 * sin(t.y * 3.14159) * (0.7 + 0.3 * noise2(t * vec2<f32>(0.9, 0.05)));
  let over = select(warp, weft, fract(floor(t.x) * 0.5 + floor(t.y) * 0.5) > 0.25);
  let weave = (over - 0.5) * 0.06;
  // the lamp, and the exposure of this photograph
  let pool = length((uv - vec2<f32>(0.38, 0.32)) * vec2<f32>(1.0, 0.55));
  let lamp = 1.04 - 0.22 * pool * pool;
  let expo = 1.0 + u.p0.x * (1.0 - u.p0.z);
  var rgb = c * (1.0 + relief + weave) * lamp * expo;
  // the camera's sensor: a gentle shoulder, and a little warmth from the tungsten lamp
  rgb = rgb * vec3<f32>(1.03, 1.0, 0.95);
  rgb = rgb / (1.0 + 0.18 * max(rgb - vec3<f32>(0.8), vec3<f32>(0.0)));
  return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
