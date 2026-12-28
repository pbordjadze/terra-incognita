// The aerial-image stand: the plate (`tex`, the forest floor as filmed on location) is projected up from
// under the stand onto its field lens, where the cels lie, and the camera above photographs both onto one
// negative. Only the plate's part is done here; the cels are laid on after, sharp, as they lay on the
// glass in the camera's focus. What comes from the process:
//   the projector: the plate is a print running at 24 frames a second, so it weaves a little in its gate
//     each frame (p0.xy, px) and carries its own grain, new each frame (p0.w: the frame)
//   the location: the sun's flecks through the canopy drift over the floor as the crowns move (time)
//   the field lens: brighter at its middle than its rim, a hot spot the stand's lamp can't quite even out
//   the print: 1970s colour negative and print, warm in the lights, the shadows a little green, its
//     blacks lifted by the second generation
// p1.x: pixels a point; p1.y: 1 for Reduce Motion (the projector held on one frame, the light still).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let e = u.p0.w;
  let uv = (px + u.p0.xy) / size;
  // a projected print is softer than the cel above it: four taps, a little apart
  let d = vec2<f32>(0.7, 0.5) * ppp / size;
  var col = (textureSample(tex, samp, uv + d).rgb + textureSample(tex, samp, uv - d).rgb
    + textureSample(tex, samp, uv + vec2<f32>(d.x, -d.y)).rgb + textureSample(tex, samp, uv - vec2<f32>(d.x, -d.y)).rgb) * 0.25;

  // sun flecks through the canopy: gaps in the crowns, drifting slowly, soft-edged on the floor
  let q = px / ppp;
  let tt = u.time * (1.0 - still);
  let f = noise2(q * 0.018 + vec2<f32>(tt * 0.05, tt * 0.021)) * 0.6
        + noise2(q * 0.045 + vec2<f32>(-tt * 0.09, tt * 0.06)) * 0.4;
  let fleck = smoothstep(0.58, 0.72, f);
  col = col * (0.78 + 0.75 * fleck * vec3<f32>(1.0, 0.94, 0.78));

  // the field lens's hot spot and its rim
  let r = length((uv - 0.5) * vec2<f32>(1.0, size.y / max(size.x, 1.0) * 0.55));
  col = col * (1.10 - 0.45 * r * r);

  // the print: warm lights, greenish shadows, lifted blacks
  let lum = dot(col, vec3<f32>(0.3, 0.59, 0.11));
  col = mix(col, vec3<f32>(lum), 0.12);
  col = col * vec3<f32>(1.04, 1.0, 0.9) + vec3<f32>(0.02, 0.035, 0.02) * (1.0 - lum);

  // the print's grain, new each projected frame, coarser than the camera's own
  let cell = floor(px / (1.6 * ppp));
  let g = hash2(cell + vec2<f32>(e * 3.17, e * 1.91)) + hash2(cell * 1.37 + vec2<f32>(e * 0.73, 4.0)) - 1.0;
  col = col + g * 0.05 * (0.4 + lum) * (1.0 - 0.7 * still);
  // dust on the plate's print: a speck in some frames
  let h = hash2(vec2<f32>(e * 0.41, 2.0));
  let at = vec2<f32>(hash2(vec2<f32>(e, 7.0)), hash2(vec2<f32>(9.0, e))) * size;
  let speck = clamp(1.6 - length(px - at) / (2.0 * ppp), 0.0, 1.0) * select(0.0, 1.0, h > 0.86) * (1.0 - still);
  col = mix(col, col * 0.3, speck);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
