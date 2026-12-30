// The background: one drawing on paper in pen and ink, shot again under every frame, as Bergdahl shot his
// backgrounds in a pass of their own. The polar night over Kvaløya hatched dark, its snowy peaks a paper
// cut-out laid on it (its cut edge throwing a hair of shadow), the shore's few lit windows, the fjord's
// far surface in level strokes, the waterline, and the water below in ruled lines that close up with depth,
// the fjord's wintering herring scraped out of the dark at the bottom.
// On it, drawn new each frame, the ball's mass in curved strokes that turn with it.
//

struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}

// the mountains' line at x (m on the drawing): Kvaløya's steep peaks near, the mainland's lower behind
fn ridge(x: f32, far: f32) -> f32 {
  var p = x * (0.07 - far * 0.025) + far * 17.0;
  var a = 0.55; var h = 0.0;
  for (var i = 0; i < 4; i++) {
    let n = 1.0 - abs(2.0 * vnoise(vec2<f32>(p, far * 7.0 + f32(i) * 3.1)) - 1.0);
    h += a * n * n;
    p = p * 2.1 + 1.7; a *= 0.45;
  }
  return (1.5 + 11.0 * h) * (1.0 - far * 0.35) + far * 2.5;
}

// screen pixels to the drawing's metres: across, and up (view height at the ring's distance)
fn sheet_m(px: vec2<f32>) -> vec2<f32> {
  return vec2<f32>((px.x - u.cx) / u.k, u.yc - (px.y - u.cy) / u.k);
}

fn waterline() -> f32 { return NEAR * sin(u.tilt); }
fn shoreline() -> f32 { return waterline() + 4.2; }

// The peaks, a cut-out: ink coverage over the sky, and how much of the sky it hides (0 none).
fn peaks(x: f32, h: f32, px: vec2<f32>) -> vec2<f32> {
  let lw = 1.1 * pt() / u.k;
  var ink = 0.0;
  var cover = 0.0;
  for (var k = 1; k >= 0; k--) {
    let far = f32(k);
    let top = ridge(x, far);
    if (h < top) {
      // snow is the paper; the shaded flanks hatched on the slant, rock in the gullies inked
      let slope = ridge(x + 0.3, far) - ridge(x - 0.3, far);
      let shade = smoothstep(0.1, 0.5, slope) * smoothstep(top - 4.0, top - 0.8, h);
      var c = hatch(px, 1.05, 4.5 * pt(), shade * (0.6 - 0.25 * far), 11.0 + far);
      // the cut edge, inked
      c = max(c, 1.0 - smoothstep(lw * 0.5, lw * 1.5, top - h));
      ink = c;
      cover = 1.0;
    } else if (k == 0 && h < ridge(x - 0.25, far) + 0.22) {
      // the cut-out's shadow on the sky drawing behind it, hatched close in short strokes, and its edge
      ink = max(ink, hatch(px, -0.95, 1.7 * pt(), 0.85, 13.0));
    }
  }
  return vec2<f32>(ink, cover);
}

// Where the ball is on this frame, in pixels, and its radius and half height there.
fn ball_px() -> vec4<f32> {
  let yb = u.ball.z;
  let vy = yb * cos(u.tilt);
  let vz = -yb * sin(u.tilt);
  let s = LENS / max(LENS + vz, 1.0);
  let c = vec2<f32>(u.cx, u.cy - (vy - u.yc) * s * u.k);
  let r = u.ball.w * s * u.k;
  return vec4<f32>(c, r, r * (0.5 + 0.45 * u.ball.x));
}

// The fjord's wintering herring, far below the carousel: the rest of its huge schools (`SOURCES.md`), the
// ones the orcas will herd up next. Drawn this frame as a cartoonist draws a crowd
// in the dark: each fish outlined and left clean paper in the hatching, its back and eye inked, all of a row
// swimming one way and the next row the other, slowly, as a wintering school mills. Their places are the
// shared clock's, so every phone shows the same fish. Returns where a fish is (1) and its ink.
fn wintering(sp: vec2<f32>, dark: f32) -> vec2<f32> {
  if (dark < 0.2) { return vec2<f32>(0.0); }
  let cw = 40.0 * pt();
  let ch = 16.0 * pt();
  let row = floor(sp.y / ch);
  let way = select(-1.0, 1.0, hash21(vec2<f32>(row, 5.0)) > 0.5);
  let speed = (4.0 + 5.0 * hash21(vec2<f32>(row, 6.0))) * pt();
  let x = sp.x - way * u.t * speed;
  let cell = vec2<f32>(floor(x / cw), row);
  if (hash21(cell + 31.0) > 0.2 + 0.6 * smoothstep(0.2, 0.8, dark)) { return vec2<f32>(0.0); }
  let c = (vec2<f32>(0.36 + 0.28 * hash21(cell + 33.0), 0.38 + 0.24 * hash21(cell + 34.0))) * vec2<f32>(cw, ch);
  let q = vec2<f32>(x - cell.x * cw, sp.y - row * ch) - c;
  // a herring: a spindle, its forked tail behind; the head the way its row swims, a little beat in it
  let L = (8.0 + 3.0 * hash21(cell + 35.0)) * pt();
  let H = 2.0 * pt();
  let ax = q.x * way / L;
  let ay = (q.y - 0.12 * H * sin(u.t * 5.0 + cell.x * 1.7) * (1.0 - ax)) / H;
  var body = (length(vec2<f32>((ax - 0.08) / 0.9, ay * (1.0 + 0.3 * ax))) - 1.0) * H;
  // the tail: two short lobes spreading back from the stalk
  let fk = clamp((-0.78 - ax) / 0.32, 0.0, 1.0);
  let tail = max(abs(abs(ay) - fk * 1.1) - 0.32, max(ax + 0.78, -1.12 - ax)) * H;
  body = min(body, tail);
  let lw = 0.8 * pt();
  if (body > lw) { return vec2<f32>(0.0); }
  // the outline inked, the side clean paper, the back a stroke, the eye a dot
  var ink = 1.0 - smoothstep(lw * 0.3, lw, abs(body + lw * 0.3));
  ink = max(ink, step(abs(ay + 0.45), 0.16) * step(abs(ax), 0.75));
  ink = max(ink, step(length(vec2<f32>((ax - 0.66) * L, (ay + 0.05) * H)), 0.8 * pt()));
  return vec2<f32>(1.0, ink);
}

// The ball's mass, drawn again each frame: strokes round its centre that turn as it mills.
fn ball_mass(px: vec2<f32>, seed: f32) -> f32 {
  let b = ball_px();
  let q = (px - b.xy) / vec2<f32>(b.z, b.w);
  let r = length(q);
  let edge = 1.0 + 0.12 * (vnoise(vec2<f32>(atan2(q.y, q.x) * 3.0, seed * 0.7)) - 0.5);
  if (r > edge) { return 0.0; }
  let th = atan2(q.y, q.x) - u.t * (0.12 + 0.25 * u.ball.x);
  let arc = vec2<f32>(th * b.z * 0.9, r * b.z);
  let tone = (0.22 + 0.5 * u.ball.x) * (1.0 - 0.6 * smoothstep(0.7, 1.0, r / edge));
  return hatch(arc, 0.0, 2.6 * pt(), tone, seed);
}

struct FO { @location(0) c: vec4<f32> };

@fragment fn fs_main(i: VO) -> FO {
  let px = i.uv * u.size;
  let m = sheet_m(px);
  let x = m.x;
  let up = m.y;
  let near = waterline();
  let shore = shoreline();
  let seed = sheet();
  // the background is one drawing: its own lines never move from frame to frame
  let still = 7.0;
  let g = 5.5 * pt();
  var ink = 0.0;
  // the drawing's paper and ruled lines are on the sheet: they pan and scale with the camera
  let sp = (m - vec2<f32>(0.0, near)) * 15.0 * pt();
  if (up > shore) {
    let h = up - shore;
    // the polar night, hatched: darker overhead, the noon twilight paler low over the mountains
    let tone = 0.3 + 0.35 * smoothstep(2.0, 24.0, h);
    ink = tone_hatch(sp, tone, g, still);
    // a few stars left as paper
    let cell = floor(sp / (14.0 * pt()));
    let star = hash21(cell + 3.0);
    let sq = fract(sp / (14.0 * pt())) - 0.5;
    if (star > 0.93 && h > 7.0 && length(sq) < 0.12) { ink = 0.0; }
    let pk = peaks(x, h, sp);
    ink = mix(ink, pk.x, pk.y);
    if (pk.y < 0.5) { ink = max(ink, pk.x); }
    // the shore's foot, a band inked solid with a pen's edge, and its few lit windows left as paper
    let aa = 0.8 / u.k;
    let foot = 1.0 - smoothstep(0.62 - aa, 0.62 + aa, h + 0.08 * sin(x * 1.3));
    ink = max(ink, foot);
    let wc = floor(x / 1.9);
    let wx = (wc + 0.3 + 0.4 * hash21(vec2<f32>(wc, 3.0))) * 1.9;
    let lit = hash21(vec2<f32>(wc, 9.0)) > 0.5;
    if (lit && abs(x - wx) < 0.14 && abs(h - 0.4) < 0.11) { ink = 0.0; }
  } else if (up > near) {
    // the far water: level strokes, closer near the shore
    let v = (up - near) / (shore - near);
    let tone = 0.3 + 0.35 * v;
    ink = hatch(sp, 0.0, g * (1.2 - 0.5 * v), tone, still);
  } else {
    // under the water: its height on the cut's face is how deep
    let y = (up - near) / cos(u.tilt);
    // the water closes up into the dark below the ball, ruled, then ruled across, until it is near black
    let floor_y = u.ball.z - u.ball.w * (0.5 + 0.45 * u.ball.x) - 0.5;
    let dark = smoothstep(0.0, 6.0, floor_y - up / cos(u.tilt));
    let tone = 0.04 + 0.2 * smoothstep(2.0, 30.0, -y) + 0.6 * dark;
    ink = hatch(sp + vec2<f32>(0.0, 2.0 * sin(sp.x * 0.02)), 0.0, g * mix(1.4, 0.75, dark), tone, still);
    ink = max(ink, hatch(sp, 0.12, g * 1.6, max(0.25 * smoothstep(2.0, 30.0, -y) - 0.25, 0.0) * 2.0, still + 2.0));
    // and deepest, ruled across once more, nearly flat
    ink = max(ink, hatch(sp, -0.16, g * 1.1, max(dark - 0.65, 0.0) * 1.6, still + 4.0));
    // and in it, the wintering school
    let w = wintering(sp, dark);
    ink = mix(ink, w.y, w.x);
    // under the surface, its skin drawn as a few wavy lines
    let sk = (up - near) * u.k;
    let wl = abs(fract((-sk + 3.0 * sin(px.x * 0.05 + u.t * 1.5)) / (4.0 * pt())) - 0.5);
    if (-sk < 14.0 * pt()) { ink = max(ink, (1.0 - smoothstep(0.08, 0.18, wl)) * 0.7); }
    // the ball's mass and the school below, drawn this frame
    ink = max(ink, ball_mass(px, seed));
    // the bang of a slap: the water drawn darker for a frame or two round the ball
    let b = ball_px();
    let dq = length((px - b.xy) / max(b.z, 1.0));
    ink = max(ink, u.misc.z * 0.35 * smoothstep(2.6, 1.0, dq) * hatch(px, -0.6, g, 0.8, seed + 9.0));
  }
  // the waterline: one heavy wavy stroke of the pen
  let wl = (up - near) * u.k + 1.2 * pt() * sin(px.x * 0.07 + u.t * 2.0);
  ink = max(ink, 1.0 - smoothstep(0.9 * pt(), 1.7 * pt(), abs(wl)));
  var o: FO;
  o.c = vec4<f32>(inked(ink), 1.0);
  return o;
}
