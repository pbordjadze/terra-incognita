// The animation stand and the print. `tex` is one exposure's artwork: the paper's ink (premultiplied) with the
// cel of birds over it. What comes from the process, not a filter:
//   the paper: a smooth white drawing board under the stand's lamps, a little warmer at the middle; India ink
//     soaks into its tooth, so a line is densest along its middle and its edges are a touch ragged
//   the cel: cellophane, which the studio used for want of cels, flattened by springs before each frame but
//     never quite flat, so a faint crinkle of sheen moves with every new cel (p1.x: the cel's seed)
//   the stand: the camera shoots between the pen's sections, so the drawing grows a frame at a time; each
//     exposure a touch lighter or darker than the last (p1.y), the artwork a hair off register (p0.xy)
//   the print: 35 mm colour release stock of the 1950s, its dyes warm in the light and a little cyan in the
//     shadows, its grain new each frame (p0.w), a speck of dirt now and then
//   the hall: the night is the cameraman stopping down and the print going blue (p0.z: how light it is)
// p1.z: pixels a point; p1.w: 1 for Reduce Motion (the stand holds still).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.z, 1.0);
  let e = u.p0.w;
  let still = u.p1.w;
  let q = px - u.p0.xy;
  let art = textureSample(tex, samp, q / size);
  let uv = px / size;
  let tp = q / ppp;

  // the board's tooth: fine, fixed (it's the same board every frame)
  let tooth = noise2(tp * 1.3) * 0.6 + noise2(tp * 0.37 + vec2<f32>(5.0, 2.0)) * 0.4;
  // ink thins at a line's ragged edge, where the tooth's peaks stay white
  let a = clamp(art.a * (0.82 + 0.4 * tooth), 0.0, 1.0);
  let ink = select(vec3<f32>(0.0), art.rgb / max(art.a, 1e-4), art.a > 1e-4);
  let lamp = 1.0 - 0.18 * length((uv - vec2<f32>(0.5, 0.42)) * vec2<f32>(1.0, 0.7));
  let board = vec3<f32>(0.955, 0.94, 0.905) * (0.985 + 0.03 * tooth) * lamp;
  var col = mix(board, ink, a);

  // the cellophane's crinkle: a faint sheen along the creases of this cel
  let sd = u.p1.x;
  let cr = noise2(uv * vec2<f32>(7.0, 13.0) + vec2<f32>(sd * 3.1, sd * 1.7));
  let crease = 1.0 - smoothstep(0.0, 0.012, abs(cr - 0.5));
  col = col + vec3<f32>(0.012) * crease * (1.0 - still);

  // the exposure and the night
  let light = clamp(u.p0.z, 0.0, 1.0);
  col = col * u.p1.y * mix(0.58, 1.0, light);
  col = mix(col * vec3<f32>(0.72, 0.84, 1.08), col, light);

  // the release print's dyes: warm highlights, a little cyan in the shadows, a soft shoulder
  let lum = dot(col, vec3<f32>(0.3, 0.59, 0.11));
  col = col + (vec3<f32>(0.03, 0.01, -0.03) * lum - vec3<f32>(0.02, -0.005, -0.012) * (1.0 - lum));
  col = col / (1.0 + 0.12 * col);
  col = col * 1.1;

  // grain, new each frame, strongest in the middle tones
  let cell = floor(px / (1.25 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  col = col + vec3<f32>(gr * 0.035 * (0.3 + 2.4 * lum * (1.0 - lum)) * (1.0 - 0.6 * still));

  // dirt on the print: a speck in a few frames
  let h = hash2(vec2<f32>(e * 0.37, 13.1));
  let at = vec2<f32>(hash2(vec2<f32>(e, 2.0)), hash2(vec2<f32>(4.0, e))) * size;
  let d = length(px - at) / ((1.5 + 2.0 * hash2(vec2<f32>(e, 7.0))) * ppp);
  let on = select(0.0, 1.0, h > 0.86) * (1.0 - still);
  col = mix(col, col * 0.3, on * clamp(1.5 - d, 0.0, 1.0));

  // the projector's fall-off
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.8)) * 1.25;
  col = col * (1.0 - 0.28 * vig * vig * vig);
  return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
