// The film recorder: Utah's colour came from a black-and-white display photographed three times onto one
// frame of film, through a red, a green and a blue filter, one exposure a separation. Each picture element is
// a spot of the tube's beam on its line, so the lines show faintly and every step of the frame buffer's
// stair-steps with them; the three exposures never quite land on one another (the filter changed between
// them), so a little red and blue fringe sits along every sharp edge; and the film adds its grain and its
// curve, the corners falling off under the camera's lens.

@group(0) @binding(1) var fbt: texture_2d<f32>;

// one separation's brightness on the tube at a point (in picture elements), the beam's spot along its line
// and the gap between lines
fn tube(q: vec2<f32>, ch: i32) -> f32 {
  let size = vec2<i32>(u.fb.xy);
  let line = floor(q.y - 0.5);
  var sum = 0.0;
  for (var k = 0; k < 2; k++) {
    let y = line + f32(k);
    let dy = q.y - (y + 0.5);
    // the spot's height across the line: the lines merge, the faintest ripple between them
    let w = exp(-(dy * dy) / (2.0 * 0.5 * 0.5));
    let yi = clamp(i32(y), 0, size.y - 1);
    // along the line the beam steps from element to element, softened a little by its own width
    let x = q.x - 0.5;
    let x0 = floor(x);
    let fx = smoothstep(0.42, 0.58, x - x0);
    let a = textureLoad(fbt, vec2(clamp(i32(x0), 0, size.x - 1), yi), 0)[ch];
    let b = textureLoad(fbt, vec2(clamp(i32(x0) + 1, 0, size.x - 1), yi), 0)[ch];
    sum += w * mix(a, b, fx);
  }
  return sum * 0.95;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let q = i.uv * u.fb.xy;
  let r = tube(q + u.film.xy, 0);
  let g = tube(q, 1);
  let b = tube(q + u.film.zw, 2);
  var c = vec3(r, g, b);
  // the film's curve: a gentle toe and shoulder, blacks a touch lifted
  c = c * c * (3.0 - 2.0 * c) * 0.35 + c * 0.65;
  c = 0.025 + c * 0.965;
  // grain, new each frame of film
  let gpx = floor(i.pos.xy / 2.0);
  let n = hash2(gpx + vec2(u.film2.x * 17.0, u.film2.x * 3.1)) - 0.5;
  c += n * 0.035 * (0.4 + c * (1.0 - c) * 2.0);
  // the lens' fall-off toward the corners
  let v = i.uv - 0.5;
  c *= 1.0 - 0.22 * dot(v * vec2(1.0, 0.7), v * vec2(1.0, 0.7));
  return vec4(clamp(c, vec3(0.0), vec3(1.0)), 1.0);
}
