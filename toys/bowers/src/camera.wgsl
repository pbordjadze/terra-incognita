// The aerial-image stand: the plate (the forest floor as filmed on location) is projected up from under
// the stand onto its field lens, where the cels lie, and the camera above photographs both onto one
// negative. `tex` is the stand (`stand.rs`): the cels at the top, the screen's size, premultiplied; the
// plate below them at half the screen's pixels. What comes from the process:
//   the projector: the plate is a print running at 24 frames a second, so it weaves a little in its gate
//     each frame (p0.xy, px) and carries its own grain, new each frame (p0.w: the frame), and it is softer
//     than the cels lying sharp on the lens
//   the location: the sun's flecks through the canopy drift over the floor as the crowns move (time)
//   the field lens: brighter at its middle than its rim, a hot spot the stand's lamp can't quite even out
//   the camera's negative and the print made from it, which both the plate and the cels go through: 1970s
//     colour, warm in the lights, the shadows a little green, its blacks lifted, and the negative's grain
//   the camera's iris, closed down round the court the female chose (center: its middle in pixels;
//     p0.z its radius; p1.z how far it is closed, 0 open; p1.w its soft edge)
// p1.x: pixels a point; p1.y: 1 for Reduce Motion (the projector held on one frame, the light still).

fn plate_at(uv: vec2<f32>, w: f32, h: f32, pw: f32, ph: f32) -> vec3<f32> {
  // within the plate's part of the stand, half a texel in from its edges so nothing of the cels bleeds in
  let q = clamp(uv, vec2<f32>(0.5 / pw, 0.5 / ph), vec2<f32>(1.0 - 0.5 / pw, 1.0 - 0.5 / ph));
  let st = vec2<f32>(q.x * pw / w, (h + q.y * ph) / (h + ph));
  return textureSampleLevel(tex, samp, st, 0.0).rgb;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let w = max(size.x, 1.0);
  let h = max(size.y, 1.0);
  let pw = max(floor(w * 0.5), 1.0);
  let ph = max(floor(h * 0.5), 1.0);
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let e = u.p0.w;
  let uv = (px + u.p0.xy) / size;
  // a projected print is softer than the cel above it: four taps, a little apart
  let d = vec2<f32>(0.7, 0.5) * ppp / size;
  var col = (plate_at(uv + d, w, h, pw, ph) + plate_at(uv - d, w, h, pw, ph)
    + plate_at(uv + vec2<f32>(d.x, -d.y), w, h, pw, ph) + plate_at(uv - vec2<f32>(d.x, -d.y), w, h, pw, ph)) * 0.25;

  // sun flecks through the canopy: gaps in the crowns, drifting slowly, soft-edged on the floor
  let q = px / ppp;
  let tt = u.time * (1.0 - still);
  let f = noise2(q * 0.018 + vec2<f32>(tt * 0.05, tt * 0.021)) * 0.6
        + noise2(q * 0.045 + vec2<f32>(-tt * 0.09, tt * 0.06)) * 0.4;
  let fleck = smoothstep(0.58, 0.72, f);
  col = col * (0.74 + 0.72 * fleck * vec3<f32>(1.0, 0.94, 0.78));

  // the field lens's hot spot and its rim
  let r = length((uv - 0.5) * vec2<f32>(1.0, size.y / max(size.x, 1.0) * 0.55));
  col = col * (1.10 - 0.45 * r * r);

  // the print's grain, new each projected frame, coarser than the camera's own
  let cell = floor(px / (1.6 * ppp));
  let lp = dot(col, vec3<f32>(0.3, 0.59, 0.11));
  let g = hash2(cell + vec2<f32>(e * 3.17, e * 1.91)) + hash2(cell * 1.37 + vec2<f32>(e * 0.73, 4.0)) - 1.0;
  col = col + g * 0.05 * (0.4 + lp) * (1.0 - 0.7 * still);
  // dust on the plate's print: a speck in some frames
  let dh = hash2(vec2<f32>(e * 0.41, 2.0));
  let at = vec2<f32>(hash2(vec2<f32>(e, 7.0)), hash2(vec2<f32>(9.0, e))) * size;
  let speck = clamp(1.6 - length(px - at) / (2.0 * ppp), 0.0, 1.0) * select(0.0, 1.0, dh > 0.86) * (1.0 - still);
  col = mix(col, col * 0.3, speck);

  // the cels, lying sharp on the lens over the projected plate
  let cel = textureSampleLevel(tex, samp, vec2<f32>(px.x / w, px.y / (h + ph)), 0.0);
  col = cel.rgb + clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)) * (1.0 - cel.a);

  // the camera's negative and its print, for plate and cels alike: warm lights, greenish shadows, lifted
  // blacks, and the negative's own finer grain
  let lum = dot(col, vec3<f32>(0.3, 0.59, 0.11));
  col = mix(col, vec3<f32>(lum), 0.10);
  col = col * vec3<f32>(1.04, 1.0, 0.91) + vec3<f32>(0.02, 0.035, 0.02) * (1.0 - lum);
  let fine = floor(px / (1.0 * ppp));
  let ng = hash2(fine * 0.93 + vec2<f32>(e * 1.13, e * 2.71)) - 0.5;
  col = col + ng * 0.035 * (0.5 + lum) * (1.0 - 0.7 * still);

  // the iris, closed down round the chosen court
  let ir = length(px - u.center);
  let shut = u.p1.z * smoothstep(u.p0.z, u.p0.z + max(u.p1.w, 1.0), ir);
  col = col * (1.0 - shut);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
