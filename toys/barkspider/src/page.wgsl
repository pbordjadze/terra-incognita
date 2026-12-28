// The sketchbook page under the camera. `tex` is the page's watercolour as pigment (red: ultramarine,
// green: sap green, blue: burnt sienna; how much lies on the paper, not a colour), painted a brushful at a
// time (`wash.rs`) at half the screen's size. What comes from the process, not a filter:
//   the paper: a sketchbook's cream cold-pressed sheet, its tooth (the bumps the brush skips over)
//   the pigment: each absorbs its own part of the light (a subtractive mix: blue and sienna make a grey,
//     green and sienna an olive); a wash dries darker at its edges, where the water carried the pigment;
//     ultramarine and sienna granulate, settling into the hollows of the tooth
//   the evening: a glaze laid over the whole page as the light goes, gold and then indigo
//   the book: its gutter's shadow at the left, the edges of the pages under this one at the right, and
//     past the page the dark of the table
//   the camera: the page is a plane in a 3-D framework; the camera moves over it (p0: the page point at the
//     middle of the screen, how near, the plane's tilt), as a page of drawings is mapped onto a 3-D camera
// p1: x the light (1 four o'clock, 0 dark), y the page turning (0..1), z the page's seed, w pixels a point.

fn sq(x: f32) -> f32 { return x * x; }

fn pigment(uv: vec2<f32>) -> vec3<f32> {
  return textureSampleLevel(tex, samp, uv, 0.0).rgb;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let size = u.size;
  let ppp = max(u.p1.w, 1.0);
  let focus = u.p0.xy;
  let zoom = max(u.p0.z, 0.2);
  let k = u.p0.w / max(size.y, 1.0);
  // the screen back onto the page (Cam::page in ink.rs)
  let e = px - size * 0.5;
  let dy = e.y / max(1.0 + k * e.y, 0.2);
  let dx = e.x * (1.0 - k * dy);
  let q = focus + vec2<f32>(dx, dy) / zoom;
  let uv = q / size;

  // past the page: the table
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
    let g = noise2(q / (6.0 * ppp) * vec2<f32>(0.15, 1.0)) * 0.03;
    return vec4<f32>(0.16 + g, 0.11 + g, 0.08 + g * 0.6, 1.0);
  }

  // the paper's tooth, fixed to the page
  let sd = u.p1.z;
  let tp = q / ppp;
  let tooth = noise2(tp * 0.9 + vec2<f32>(sd * 13.0, sd * 3.0)) * 0.55
            + noise2(tp * 0.33 + vec2<f32>(sd * 5.0, 7.0)) * 0.3
            + noise2(tp * 0.07 + vec2<f32>(sd, 1.0)) * 0.15;

  // the page turning: the sheet coming over from the right is bare paper; its edge throws a shadow
  let turn = u.p1.y;
  let edge = 1.0 - turn * 1.15;
  let over = select(0.0, 1.0, uv.x > edge && turn > 0.0);

  // the pigment, and how it dried: pooled at its edges (against the wash round it), settled in the tooth
  let t = 2.5 / size;
  let c = pigment(uv);
  let ring = (pigment(uv + vec2<f32>(t.x * 3.0, 0.0)) + pigment(uv - vec2<f32>(t.x * 3.0, 0.0))
            + pigment(uv + vec2<f32>(0.0, t.y * 3.0)) + pigment(uv - vec2<f32>(0.0, t.y * 3.0))) * 0.25;
  let wide = (pigment(uv + vec2<f32>(t.x * 9.0, t.y * 4.0)) + pigment(uv - vec2<f32>(t.x * 9.0, t.y * 4.0))
            + pigment(uv + vec2<f32>(-t.x * 4.0, t.y * 9.0)) + pigment(uv - vec2<f32>(-t.x * 4.0, t.y * 9.0))) * 0.25;
  let pool = max(c - wide, vec3<f32>(0.0)) * 0.7 + max(c - ring, vec3<f32>(0.0)) * 0.45;
  let gran = vec3<f32>(1.0, 0.35, 0.7) * (tooth - 0.5) * 1.1;
  var d = (c + pool) * (vec3<f32>(1.0) - gran * 0.55);
  d = d * (1.0 - over);

  // the evening's glaze, over everything painted and bare: gold, then indigo (granulating too)
  let light = clamp(u.p1.x, 0.0, 1.0);
  let late = 1.0 - light;
  let gold = 0.22 * smoothstep(0.0, 0.6, late) * (1.0 - over);
  let night = sq(smoothstep(0.35, 1.0, late)) * 1.25 * (1.0 + 0.35 * (tooth - 0.5)) * (1.0 - over);

  // each pigment's absorption (red, green, blue)
  let ka = vec3<f32>(2.3, 1.5, 0.35);
  let kg = vec3<f32>(1.55, 0.5, 2.1);
  let ks = vec3<f32>(0.42, 1.2, 1.95);
  let kgold = vec3<f32>(0.05, 0.3, 1.1);
  let kind = vec3<f32>(1.35, 1.15, 0.75);
  let dens = ka * d.x + kg * d.y + ks * d.z + kgold * gold + kind * night;
  let paper = vec3<f32>(0.957, 0.93, 0.855) * (0.965 + 0.06 * tooth);
  var col = paper * exp(-dens);

  // the book: the gutter's shadow, and the edges of the pages beneath at the right
  let gut = smoothstep(0.06, 0.0, uv.x);
  col = col * (1.0 - 0.45 * gut * gut);
  let leaves = fract(uv.x * size.x / (2.2 * ppp));
  let stack = select(0.0, 1.0, uv.x > 0.988) * smoothstep(0.35, 0.5, leaves) * 0.25;
  col = col * (1.0 - stack);
  // the turning sheet's shadow on the page it covers, and its own curve of light
  let sh = select(0.0, 1.0, uv.x <= edge && turn > 0.0) * smoothstep(0.08, 0.0, edge - uv.x) * 0.35;
  col = col * (1.0 - sh) + vec3<f32>(0.02, 0.015, 0.0) * over * smoothstep(0.0, 0.05, uv.x - edge);
  return vec4<f32>(col, 1.0);
}
