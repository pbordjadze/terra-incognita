// The camera: the two sheets photographed onto one frame of colour film, as the Hubleys shot Moonbird's.
// The layer holds the water's sheet in its top half (wax crayon marks: colour and how hard) and the women's
// sheet in its bottom half (paper where a figure is, black oil paint round it).
//
// The water's sheet as the camera saw it: the paper's tooth, which the crayon caught only on its tops; then
// ink washed over the whole sheet, pooling in the tooth's hollows and in the brush's passes, resisted by
// the wax (the crayon shows through it, beaded with a few specks); exposed once. Then the film rolled back and
// the women's sheet exposed over it, half as long: their paper adds its light, their black adds nothing, its
// thinner brushing a little texture. Each pass is weaved in the gate on its own. The print: a soft
// shoulder, grain a frame at a time, a little flicker.
//
// u.scale: the share of the layer's height each sheet takes. p0: the water pass's and the women's pass's weave (px); p1: film frame, drawing, pixels a point, still.

fn sq(x: f32) -> f32 { return x * x; }

fn fbm(p: vec2<f32>) -> f32 {
  var a = 0.5; var s = 0.0; var q = p;
  for (var i = 0; i < 4; i = i + 1) { s = s + a * noise2(q); q = q * 2.03 + vec2<f32>(17.1, 9.3); a = a * 0.5; }
  return s;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let ppp = max(u.p1.z, 1.0);
  let still = u.p1.w;
  let drawing = u.p1.y;
  // each drawing its own sheet of paper (one sheet for a still)
  let sheet = vec2<f32>(fract(drawing * 0.6180339) * 913.0, fract(drawing * 0.4142135) * 677.0) * (1.0 - still);
  let pt = px / ppp;

  // the paper's tooth: fine bumps and a few fibres
  let tooth = 0.65 * noise2((pt + sheet) * 1.35) + 0.35 * noise2((pt + sheet) * 3.1 + vec2<f32>(4.0, 1.0));
  let fibre = noise2(vec2<f32>(pt.x * 0.25 + pt.y * 0.9, pt.y * 0.12) + sheet);

  // the water pass
  let uvw = (px + u.p0.xy) / u.size;
  let w = textureSample(tex, samp, vec2<f32>(uvw.x, clamp(uvw.y, 0.0, 0.999) * u.scale));
  let wa = clamp(w.a, 0.0, 1.0);
  let crayon = select(vec3<f32>(0.0), w.rgb / max(w.a, 1e-4), w.a > 1e-4);
  // the crayon catches the tooth's tops: pressed harder, it fills the hollows too
  let caught = clamp((wa * 1.25 - (1.0 - tooth) * 0.95) * 3.0, 0.0, 1.0);

  // the ink: a wash in broad passes of the brush, denser in the tooth's hollows
  let strokes = fbm(vec2<f32>(pt.x * 0.006 + pt.y * 0.004, pt.y * 0.011) + sheet * 0.01);
  let pool = fbm(pt * 0.03 + sheet * 0.02);
  var ink = 0.95 + 0.45 * (strokes - 0.5) + 0.25 * (pool - 0.5) + 0.35 * (0.55 - tooth);
  // deeper toward the screen's edges: the pool's deep water
  let edge = length((px / u.size - vec2<f32>(0.5)) * vec2<f32>(1.0, 1.3));
  ink = ink + 0.35 * smoothstep(0.35, 0.75, edge);
  let paper = vec3<f32>(0.94, 0.91, 0.83) * (0.96 + 0.06 * fibre);
  let washed = paper * exp(-ink * vec3<f32>(2.7, 1.25, 0.85));
  // the ink beads on the wax: a few specks stay
  let speck = step(0.83, noise2((pt + sheet) * 2.3 + vec2<f32>(31.0, 7.0)));
  let wax = mix(crayon * (0.9 + 0.1 * tooth), crayon * 0.45, speck * 0.6);
  let water = mix(washed, wax, caught);

  // the women's pass, shot over it
  let uvc = (px + u.p0.zw) / u.size;
  let c = textureSample(tex, samp, vec2<f32>(uvc.x, 1.0 - u.scale + clamp(uvc.y, 0.001, 1.0) * u.scale));
  // the figure's paper catches the tooth too where its edge is soft: a ragged wax edge, not a cut one
  let fig = clamp((c.a * 1.3 - (1.0 - tooth) * 0.45) * 2.2, 0.0, 1.0) * step(0.02, c.a);
  let figure = c.rgb * (0.86 + 0.14 * tooth);
  // round them, black oil paint: thick it gives nothing, its thin strokes a trace of grey
  let brush = noise2(vec2<f32>(pt.x * 0.05, pt.y * 0.5 + pt.x * 0.2) + sheet * 0.05);
  let oil = vec3<f32>(0.03) * smoothstep(0.6, 0.95, brush) * (1.0 - fig);
  let second = (figure * fig + oil) * 1.15;

  // the print
  let exposure = water * 1.05 + second;
  var col = vec3<f32>(1.0) - exp(-exposure * vec3<f32>(1.25, 1.2, 1.15));
  col = col / (vec3<f32>(1.0) - exp(-vec3<f32>(1.25, 1.2, 1.15) * 1.1));
  // a slightly warm print, and its grain, new each film frame (still: none moving)
  col = col * vec3<f32>(1.02, 1.0, 0.96);
  let f = u.p1.x * (1.0 - still);
  let g = noise2(px / (1.3 * ppp) + vec2<f32>(fract(f * 0.37) * 500.0, fract(f * 0.73) * 500.0)) - 0.5;
  let mids = 4.0 * col * (vec3<f32>(1.0) - col);
  col = col + g * 0.07 * mids;
  let vig = 1.0 - 0.18 * sq(clamp(edge - 0.3, 0.0, 1.0) * 1.6);
  col = clamp(col * vig, vec3<f32>(0.0), vec3<f32>(1.0));
  return vec4<f32>(col, 1.0);
}
