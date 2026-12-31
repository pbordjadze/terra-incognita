// The rostrum camera and the release print: the cels and the painted card (`tex`) lit on the animation
// stand and photographed a frame at a time on 35 mm colour negative, then printed and projected. What comes
// from the process, not a filter:
//   the stand: the cels lie under a glass platen on pegs, so they register well but not perfectly: each
//     exposure the whole stack sits a hair differently (p0.xy, pixels); the two lamps light it a little
//     unevenly, brighter at the middle
//   the paint: gouache on the back of the cel dries a little uneven, thicker where the brush went back over
//     it; the card's paint shows the same, more (p1.x: the drawing's number, as each drawing is its own
//     painting)
//   the camera: each exposure a touch lighter or darker than the last (p0.z), as a stand's lamps and
//     shutter were
//   the print: a 1960 colour print, its dyes not quite pure, the shadows a little lifted and warm, its
//     grain new in every frame, the dirt of the lab and the projector now and then (p0.w: the frame)
// p1.y: pixels a point; p1.z: 1 for Reduce Motion (the camera holds still: no weave, no flicker, no dirt).

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.y, 1.0);
  let still = u.p1.z;
  let e = u.p0.w;
  let q = px - u.p0.xy;
  var col = textureSample(tex, samp, q / size).rgb;

  // the gouache: its body uneven in broad soft patches, and the brush's drag across it
  let tp = q / ppp;
  let sd = u.p1.x;
  let blot = noise2(tp * 0.018 + vec2<f32>(sd * 0.0, 3.0)) - 0.5;
  let drag = noise2(vec2<f32>(tp.x * 0.004, tp.y * 0.09) + vec2<f32>(7.0, sd * 0.37)) - 0.5;
  let body = 1.0 + 0.05 * blot + 0.035 * drag;
  col = col * body;

  // the stand's lamps: the middle a little brighter
  let uv = px / size;
  let pool = length((uv - vec2<f32>(0.5, 0.48)) * vec2<f32>(1.0, 0.7));
  col = col * (1.04 - 0.16 * pool * pool) * u.p0.z;

  // the print: dyes that bleed into each other a little, shadows lifted and warm, highlights a little cream
  let l = dot(col, vec3<f32>(0.3, 0.55, 0.15));
  col = mix(vec3<f32>(l), col, 0.9);
  col = col * vec3<f32>(0.97, 0.95, 0.9) + vec3<f32>(0.045, 0.03, 0.035) * (1.0 - l);
  col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.0));
  col = mix(col, col * col * (3.0 - 2.0 * col), 0.3);

  // grain: clumps of dye, new each frame, strongest in the middle tones
  let cell = floor(px / (1.2 * ppp));
  let g = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  let lum = dot(col, vec3<f32>(0.33));
  col = col + vec3<f32>(g * 0.04 * (0.3 + 2.2 * lum * (1.0 - lum)) * (1.0 - 0.6 * still));

  // dirt: dust on the negative prints white, on the print black; a speck or two in some frames
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (1.0 + 2.2 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.95) * (1.0 - still) * clamp(1.5 - d, 0.0, 1.0);
    let white = select(0.0, 1.0, i == 0);
    col = mix(col, mix(col * 0.3, vec3<f32>(0.96, 0.94, 0.88), white), on);
  }

  // the projector's fall-off at the corners
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.72)) * 1.3;
  col = col * (1.0 - 0.28 * vig * vig * vig);
  return vec4<f32>(col, 1.0);
}
