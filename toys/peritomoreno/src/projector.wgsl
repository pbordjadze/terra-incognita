// The projector: its lamp through one frame of the scratched, bleached and inked film (`tex`: the left half
// how much emulsion is gone, red; the right half the inks, what they take from red, green and blue). What
// comes from the process, not a filter:
//   the black: fogged film developed to full density lets a little lamp through, never none
//   the bleach: household bleach eats the silver unevenly, leaving a grey bloom and tide marks, new on every
//     frame because every frame was washed by hand
//   the inks: transparent dyes, each subtracting its colour (Beer's law): two inks over each other darken
//   the strip: no camera, so no grain of a second exposure; but the print's dust (black on the clear film),
//     and the wear of the projector's gate scratching the black (white flecks, a short run of scratch now and then)
//   the projector: its gate steadies the strip a little unevenly (p0.xy weave, px), its shutter flickers
//     (p0.w), a warm tungsten lamp falling off at the corners
// p0.z: the frame number; p1.x: pixels a point; p1.y: 1 for Reduce Motion (the strip held still); p1.z where
// the ink half starts and p1.w one half's width, as parts of the texture's width.

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.x, 1.0);
  let still = u.p1.y;
  let e = u.p0.z;
  let q = px + u.p0.xy;
  let uv = clamp(q / size, vec2<f32>(0.001, 0.001), vec2<f32>(0.999, 0.999));
  let open = textureSample(tex, samp, vec2<f32>(uv.x * u.p1.w, uv.y)).r;
  let ink = textureSample(tex, samp, vec2<f32>(u.p1.z + uv.x * u.p1.w, uv.y)).rgb;

  // the bleach's bloom: where the emulsion is only half gone it is mottled, as a wash dries
  let tp = q / ppp;
  let fe = e * (1.0 - still);
  let mottle = noise2(tp * 0.09 + vec2<f32>(fe * 0.71, fe * 0.37)) * 0.6
             + noise2(tp * 0.31 + vec2<f32>(fe * 1.3, 2.0)) * 0.4;
  let half_gone = clamp(open, 0.0, 1.0);
  var clear = half_gone * (0.78 + 0.34 * mottle * (1.0 - half_gone * 0.5));
  clear = clamp(clear, 0.0, 1.0);

  // the grain of what emulsion is left, different on every frame
  let grain = hash2(floor(tp * 0.9) + vec2<f32>(fe * 0.13, fe * 0.29)) - 0.5;
  clear = clamp(clear * (1.0 + 0.22 * grain * (1.0 - still)), 0.0, 1.0);

  // the inks: subtractive, layered
  let through = exp(-2.4 * ink);

  // the fogged black left as it was
  let black = 0.012;
  var light = vec3<f32>(black) + through * clear * 0.97;

  // dust in the gate: black specks on the clear film, a few each frame
  for (var i = 0; i < 3; i = i + 1) {
    let h = hash2(vec2<f32>(e * 0.37, f32(i) * 13.1));
    let at = vec2<f32>(hash2(vec2<f32>(e, f32(i) + 2.0)), hash2(vec2<f32>(f32(i) + 4.0, e))) * size;
    let rad = (0.8 + 2.4 * hash2(vec2<f32>(e, f32(i) * 7.0))) * ppp;
    let d = length(px - at) / rad;
    let on = select(0.0, 1.0, h > 0.55) * (1.0 - still);
    light = mix(light, light * 0.15, on * clamp(1.5 - d, 0.0, 1.0));
  }
  // the wear: white flecks where the black has been scraped in the gate
  let cell = floor(px / (2.2 * ppp));
  let fleck = select(0.0, 1.0, hash2(cell + vec2<f32>(fe * 3.1, fe * 1.7)) > 0.998) * (1.0 - still);
  light = light + vec3<f32>(0.55, 0.52, 0.45) * fleck;
  // a scratch run into a few frames of the strip, now and then: a short stretch of it, in a different place
  // on each frame it crosses, flickering as the gate catches it
  let rk = floor(e / 7.0);
  let flick = select(0.0, 1.0, hash2(vec2<f32>(e, 5.7)) > 0.35);
  let run_on = select(0.0, 1.0, hash2(vec2<f32>(rk, 9.3)) > 0.4) * flick * (1.0 - still);
  let rx = (0.1 + 0.8 * hash2(vec2<f32>(rk, 1.1))) * size.x + 3.0 * ppp * sin(e * 0.4 + uv.y * 3.0);
  let ry = hash2(vec2<f32>(e, 3.3));
  let along = clamp(1.0 - abs(uv.y - ry) / 0.07, 0.0, 1.0);
  let run_line = clamp(1.0 - abs(px.x - rx) / (0.6 * ppp), 0.0, 1.0) * run_on * along;
  light = light + vec3<f32>(0.35, 0.33, 0.3) * run_line * (1.0 - clear);

  // the lamp: warm, flickering with the shutter, falling off to the corners
  let vig = length((px / size - 0.5) * vec2<f32>(1.0, 0.72)) * 1.25;
  let lamp = vec3<f32>(1.0, 0.95, 0.86) * u.p0.w * (1.0 - 0.36 * vig * vig * vig);
  let col = light * lamp;
  return vec4<f32>(pow(col, vec3<f32>(0.92)), 1.0);
}
