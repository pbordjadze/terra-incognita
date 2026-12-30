// The camera and the print: the stage (`tex`: the background sheet with the cel clipped over it under the
// glass, as Hurd's patent has it) photographed a frame at a time on orthochromatic negative, printed, and the
// print dyed in a tint bath for its scene. What comes from the process, not a filter:
//   orthochromatic stock: blind to red (the greys keep their values; the cranes' red crowns are laid on
//     the print by stencil); its S-shaped curve; its grain, new each frame
//   the stand: each drawing's cel lies a hair differently on the pegs (p1.zw, px); the lamps' exposure a
//     little different each frame (p0.y)
//   the printer and the projector: the gate's weave, white sparkle where the negative took dust, the lamp's
//     fall-off at the corners
//   the tint (centre.xy, p0.x: its colour): the print's base dyed, so the whites take the dye and the
//     blacks stay black; a new scene is a new piece of print, spliced in (p1.y: the splice, a jump and a
//     flash)
//   the iris (scale: its radius, a share of the half-diagonal), closing on the end of the night and opening
//     on the next
// time: the frame's number; p0.z: the drawing's; p0.w: pixels a point; p1.x: 1 for Reduce Motion.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let e = u.time;
  let ppp = max(u.p0.w, 1.0);
  let still = u.p1.x;
  let moving = 1.0 - still;
  let weave = (vec2<f32>(hash2(vec2<f32>(e, 1.7)), hash2(vec2<f32>(e, 5.3))) - 0.5) * vec2<f32>(0.7, 1.1) * ppp * moving;
  let jump = vec2<f32>(0.0, u.p1.y * size.y * 0.035 * moving);
  let q = px + weave + u.p1.zw * moving + jump;
  let c = textureSample(tex, samp, clamp(q / size, vec2<f32>(0.0), vec2<f32>(1.0))).rgb;

  // the stencil: every crane's crown, marked on the cel in the stencil's red and coloured red on the print by
  // hand through a cut stencil, as the colour houses did; the mark's blue says how deep a red to lay (the
  // reader's the brightest, a person's brighter than the roost's own: figure::STENCIL, PEOPLE, CROWN)
  let st = smoothstep(0.55, 0.8, c.r - c.g) * (1.0 - smoothstep(0.0, 0.04, c.g));
  let deep = 1.0 - clamp(c.b * 2.4, 0.0, 0.7);
  // the orthochromatic negative: blue and green, no red
  var lum = dot(c, vec3<f32>(0.02, 0.38, 0.6));
  lum = mix(lum, 0.3 + 0.5 * deep, st);
  lum = clamp(lum * u.p0.y, 0.0, 1.0);
  // the stock's curve, toe and shoulder
  lum = mix(lum, lum * lum * (3.0 - 2.0 * lum), 0.6);

  // grain: clumps of silver, new each frame, strongest in the middle greys
  let cell = floor(px / (1.25 * ppp));
  let gr = hash2(cell + vec2<f32>(e * 7.13, e * 3.31)) + hash2(cell * 1.7 + vec2<f32>(e * 1.9, 0.0)) - 1.0;
  lum = lum + gr * 0.06 * (0.3 + 2.2 * lum * (1.0 - lum)) * (1.0 - 0.6 * still);

  // the negative's dust prints as white sparkle (the print's dark specks are left out: in a still they read
  // as a fault in the drawing, not the film)
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (0.8 + 2.2 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.7) * moving;
    lum = mix(lum, 1.0, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // the splice: the frame after it a little brighter where the cement is
  lum = lum + u.p1.y * 0.25;

  // the projector's lamp, falling off to the corners
  let uv = px / size;
  let vig = length((uv - 0.5) * vec2<f32>(1.0, 0.7)) * 1.35;
  lum = clamp(lum * (1.0 - 0.38 * vig * vig * vig), 0.0, 1.0);

  // the dyed base
  let tint = vec3<f32>(u.center.x, u.center.y, u.p0.x);
  var col = tint * lum + vec3<f32>(0.006);
  col = mix(col, vec3<f32>(0.86, 0.12, 0.09) * lum, st);

  // the iris
  let hd = length(size) * 0.5;
  let rad = u.scale * hd;
  let d = length(px - size * vec2<f32>(0.5, 0.52));
  let open = clamp((rad - d) / (2.0 * ppp), 0.0, 1.0);
  col = col * open;
  return vec4<f32>(col, 1.0);
}
