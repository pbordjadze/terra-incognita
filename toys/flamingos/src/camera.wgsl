// The animation camera: each sheet of paper laid under the NFB's camera and shot a frame at a time on
// colour negative, and the print projected. What comes from the process, not a filter:
//   the sheet: laid on pegs, so it sits nearly, not exactly, the same each drawing (p0.x: drawing number);
//   the camera: one exposure a frame (p0.y: frame number), each a touch lighter or darker than the last;
//   the film: colour stock's grain, new in each frame, a speck of dust now and then;
//   the print: a little warm, its blacks lifted, its corners darker under the projector.
// p0.z: pixels a point; p0.w: 1 for Reduce Motion (the camera holds still).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let d = u.p0.x;
  let e = u.p0.y;
  let ppp = max(u.p0.z, 1.0);
  let still = u.p0.w;
  let jig = (vec2<f32>(hash2(vec2<f32>(d, 1.7)), hash2(vec2<f32>(d, 5.3))) - 0.5) * 0.7 * ppp * (1.0 - still);
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 2.1)), hash2(vec2<f32>(e, 8.3))) - 0.5) * 0.5 * ppp * (1.0 - still);
  var c = textureSampleLevel(tex, samp, (px + jig + weave) / size, 0.0).rgb;
  // the exposure
  let flick = 1.0 + (hash2(vec2<f32>(e, 3.3)) - 0.5) * 0.035 * (1.0 - still);
  c = c * flick;
  // grain: clumps of dye, new each frame, strongest in the middle tones
  let cell = floor(px / (1.3 * ppp));
  let g = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = c + vec3<f32>(g * 0.035 * (0.4 + 2.0 * l * (1.0 - l)) * (1.0 - 0.6 * still));
  // dust: a dark speck in some frames
  let h = hash2(vec2<f32>(e * 0.37, 9.1));
  let at = vec2<f32>(hash2(vec2<f32>(e, 2.0)), hash2(vec2<f32>(4.0, e))) * size;
  let rad = (1.0 + 2.0 * hash2(vec2<f32>(e, 7.0))) * ppp;
  let on = select(0.0, 1.0, h > 0.9) * (1.0 - still);
  c = mix(c, c * 0.35, on * clamp(1.5 - length(px - at) / rad, 0.0, 1.0));
  // the print and the projector
  c = vec3<f32>(0.018, 0.014, 0.016) + c * vec3<f32>(0.985, 0.97, 0.94);
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.25;
  c = c * (1.0 - 0.22 * vig * vig * vig);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
