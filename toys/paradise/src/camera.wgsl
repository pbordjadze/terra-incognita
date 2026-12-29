// The projector: each exposure of the clay (`tex`), photographed a frame at a time on 16 mm colour reversal
// film and projected. What comes from the process, not a filter:
//   the camera: a 16 mm camera stopped one frame at a time, each exposure a little lighter or darker than
//     the last (the lamps' mains, the shutter), and the film sitting a little differently in the gate each
//     frame (p0.xy weave, px)
//   the film: a reversal stock's deep blacks and saturated dyes, its curve's toe and shoulder; its grain as
//     dye clouds, new in every frame (p0.w: the frame number); a speck of dust now and then
//   the projector: its lamp's warmth and fall-off at the corners
// p0.z: pixels a point; p1.x: 1 for Reduce Motion (the camera holds still: no weave, no flicker, no dust).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p0.z, 1.0);
  let still = u.p1.x;
  let e = u.p0.w;
  let q = px + u.p0.xy * (1.0 - still);
  var c = textureSample(tex, samp, clamp(q / size, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;
  // reversal colour: saturated dyes, an S-curve with a deep toe
  let l = dot(c, vec3<f32>(0.3, 0.55, 0.15));
  c = max(mix(vec3<f32>(l), c, 1.22), vec3<f32>(0.0));
  c = c / (c + vec3<f32>(0.62)) * 1.55;
  c = c * c * (3.0 - 2.0 * c) * 0.45 + c * 0.55;
  // dye clouds: each layer's grain on its own, new each frame
  let cell = floor(px / (1.6 * ppp));
  let gr = vec3<f32>(
    hash2(cell + vec2<f32>(e * 7.13, e * 3.31)),
    hash2(cell * 1.31 + vec2<f32>(e * 1.9, 5.0)),
    hash2(cell * 0.77 + vec2<f32>(3.0, e * 2.7))) - 0.5;
  let mid = clamp(4.0 * l * (1.0 - l), 0.0, 1.0);
  c = c + gr * 0.12 * (0.4 + mid) * (1.0 - 0.6 * still);
  // a speck of dust on the film now and then
  let uv = px / size;
  for (var i = 0; i < 2; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.5 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.86) * (1.0 - still);
    c = mix(c, c * 0.2, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // the projector's lamp
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.35;
  c = c * (1.0 - 0.38 * vig * vig * vig);
  // the gate's lower edge, out of the lamp: the nearest litter falls into the dark
  c = c * (1.0 - 0.8 * smoothstep(0.84, 1.0, uv.y));
  c = c * vec3<f32>(1.03, 1.0, 0.95);
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
