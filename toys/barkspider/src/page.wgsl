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
// center: the sun on the page (page pixels), scale its radius: lifted out of the sky's wash with a damp
//   brush, so the paper shows through warm, and glittering down the water under it.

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

  // past the page: the table, its wood's grain, and the book's shadow on it
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
    let g = noise2(q / (6.0 * ppp) * vec2<f32>(0.15, 1.0)) * 0.035 + noise2(q / (40.0 * ppp)) * 0.02;
    let out = max(max(-uv.x, uv.x - 1.0) * size.x, max(-uv.y, uv.y - 1.0) * size.y);
    let shadow = 1.0 - 0.55 * smoothstep(14.0 * ppp, 0.0, out);
    return vec4<f32>(vec3<f32>(0.2 + g, 0.135 + g, 0.09 + g * 0.6) * shadow, 1.0);
  }

  // the paper's tooth, fixed to the page: cold-pressed bumps, lit from the upper left
  let sd = u.p1.z;
  let tp = q / ppp;
  let bump = noise2(tp * 0.55 + vec2<f32>(sd * 13.0, sd * 3.0)) * 0.6
           + noise2(tp * 0.21 + vec2<f32>(sd * 5.0, 7.0)) * 0.4;
  let bump2 = noise2((tp + vec2<f32>(0.9, 0.9)) * 0.55 + vec2<f32>(sd * 13.0, sd * 3.0)) * 0.6
            + noise2((tp + vec2<f32>(0.9, 0.9)) * 0.21 + vec2<f32>(sd * 5.0, 7.0)) * 0.4;
  // the sheet isn't even: its sizing and pressing vary, so the tooth is rough in some places, nearly
  // smooth in others, and finer here than there
  let vary = 0.35 + 1.3 * noise2(tp * 0.011 + vec2<f32>(sd * 2.0, 4.0));
  let fine = noise2(tp * 1.3 + vec2<f32>(sd * 7.0, 2.0));
  let relief = (bump - bump2) * vary;
  let tooth = 0.5 + (bump * 0.75 + fine * 0.1 + noise2(tp * 0.06 + vec2<f32>(sd, 1.0)) * 0.15 - 0.5) * vary;

  // the page turning: the sheet coming over from the right is bare paper; its edge throws a shadow
  let turn = u.p1.y;
  let edge = 1.0 - turn * 1.15;
  let over = select(0.0, 1.0, uv.x > edge && turn > 0.0);

  // the pigment, and how it dried: the wet edge wanders where the paper drank it unevenly, so the
  // sample is pushed about a little; pooled dark at its edges (against the wash round it); settled in the
  // tooth
  let wob = vec2<f32>(noise2(tp * 0.045 + vec2<f32>(sd, 3.0)), noise2(tp * 0.045 + vec2<f32>(5.0, sd))) - 0.5
          + (vec2<f32>(noise2(tp * 0.16 + vec2<f32>(sd, 9.0)), noise2(tp * 0.16 + vec2<f32>(2.0, sd))) - 0.5) * 0.35;
  let wv = uv + wob * 7.0 * ppp / size;
  let t = 2.5 / size;
  var c = pigment(wv);
  let ring = (pigment(wv + vec2<f32>(t.x * 3.0, 0.0)) + pigment(wv - vec2<f32>(t.x * 3.0, 0.0))
            + pigment(wv + vec2<f32>(0.0, t.y * 3.0)) + pigment(wv - vec2<f32>(0.0, t.y * 3.0))) * 0.25;
  let wide = (pigment(wv + vec2<f32>(t.x * 9.0, t.y * 4.0)) + pigment(wv - vec2<f32>(t.x * 9.0, t.y * 4.0))
            + pigment(wv + vec2<f32>(-t.x * 4.0, t.y * 9.0)) + pigment(wv - vec2<f32>(-t.x * 4.0, t.y * 9.0))) * 0.25;
  // the sun lifted out: the sky's blue and warm haze taken up inside a ragged disc, the leaves left
  let sun = u.center;
  let sr = max(u.scale, 1.0);
  let sdist = length(q - sun) + (noise2(tp * 0.3) - 0.5) * 3.0 * ppp;
  let lift = smoothstep(sr, sr - 2.0 * ppp, sdist) * (1.0 - smoothstep(0.16, 0.24, c.y));
  // and its path on the water below the far bank, broken into rows of light
  let water = size.y * 0.78 + 2.0 * ppp;
  let below = q.y - water;
  let row = step(0.45, noise2(vec2<f32>(q.x / (9.0 * ppp), q.y / (2.2 * ppp))));
  let path = select(0.0, 1.0, below > 0.0) * row
           * smoothstep(sr * (0.5 + below / size.y * 2.0), 0.0, abs(q.x - sun.x))
           * smoothstep(size.y * 0.2, 0.0, below);
  let lifted = max(lift, path * 0.8);
  c = c * vec3<f32>(1.0 - 0.88 * lifted, 1.0 - 0.3 * lifted, 1.0 - 0.75 * lifted);
  let pool = max(c - wide, vec3<f32>(0.0)) * 1.3 + max(c - ring, vec3<f32>(0.0)) * 0.9;
  let gran = vec3<f32>(1.0, 0.35, 0.7) * (tooth - 0.5) * 1.3 + vec3<f32>(0.5, 0.2, 0.35) * relief;
  var d = (c + pool) * (vec3<f32>(1.0) - gran * 0.6);
  // dry brush: where the sheet is roughest the brush skipped the tooth's peaks, leaving white flecks
  d = d * (1.0 - 0.45 * smoothstep(0.66, 0.9, tooth) * smoothstep(0.9, 1.4, vary));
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
  // the sun's own touch of gamboge, deepening toward orange as it goes down; its rim where the lift dried
  let sunglaze = lift * (0.35 + 0.5 * late) + smoothstep(sr - 3.0 * ppp, sr, sdist) * lift * 0.5;
  let korange = vec3<f32>(0.0, 0.55, 1.6);
  let dens = ka * d.x + kg * d.y + ks * d.z + kgold * gold + kind * night * (1.0 - 0.5 * lift)
           + mix(kgold, korange, late) * sunglaze * (1.0 - over);
  let paper = vec3<f32>(0.957, 0.93, 0.855) * (0.97 + 0.035 * tooth + 0.09 * relief);
  var col = paper * exp(-dens);
  // the river's light, drawn anew each drawing (time comes in steps of a twelfth of a second, still
  // under reduced motion): short dashes of white gouache along the water, drifting downstream with the
  // breeze and winking as the surface moves, fewer and dimmer as the evening goes
  let tt = u.time;
  let wq = vec2<f32>(q.x / (16.0 * ppp) - tt * 0.35, q.y / (2.0 * ppp));
  let wink = noise2(wq + vec2<f32>(0.0, floor(tt * 3.0) * 0.37));
  let deep = smoothstep(0.0, 6.0 * ppp, below) * (1.0 - 0.6 * smoothstep(size.y * 0.15, size.y * 0.22, below));
  let spark = smoothstep(0.72, 0.8, wink) * deep * (0.35 + 0.65 * light) * (1.0 - over);
  col = mix(col, vec3<f32>(0.99, 0.97, 0.9), spark * 0.75);

  // the book: the gutter's shadow and its binding thread, and the edges of the pages beneath at the right
  let gut = smoothstep(0.075, 0.0, uv.x);
  col = col * (1.0 - 0.55 * gut * gut);
  let gx = q.x - 0.016 * size.x;
  let stitch = select(0.0, 1.0, abs(gx) < 0.9 * ppp && fract(q.y / (26.0 * ppp)) < 0.45);
  col = mix(col, vec3<f32>(0.42, 0.36, 0.3) * 0.6, stitch * 0.7);
  let leaves = fract(uv.x * size.x / (2.2 * ppp));
  let stack = select(0.0, 1.0, uv.x > 0.988) * smoothstep(0.35, 0.5, leaves) * 0.25;
  col = col * (1.0 - stack);
  // the turning sheet's shadow on the page it covers, and its own curve of light
  let sh = select(0.0, 1.0, uv.x <= edge && turn > 0.0) * smoothstep(0.08, 0.0, edge - uv.x) * 0.35;
  col = col * (1.0 - sh) + vec3<f32>(0.02, 0.015, 0.0) * over * smoothstep(0.0, 0.05, uv.x - edge);
  return vec4<f32>(col, 1.0);
}
