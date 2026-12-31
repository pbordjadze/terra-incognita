// The camera: each frame the held background (t0), the waves' drawing of the cycle that is due (t1..t4, four
// drawings to a picture, one in each channel) and the cel of the moment (t5: the bottles, their tracks, the
// note's ink, drawn in black and white India ink) laid one on another under the lens and shot onto black-and-white
// stock. A close view (`u.spare1.x` on, `.y` its horizon) fills the frame with its own held sky and sea, the cel
// over it alone; an iris (`u.spare0`) opens and closes on it; the camera can truck in on the chart (`u.spare2`). The note is a sheet of paper laid over all
// (`u.card`), its own cel of ink over it (t6). The print carries what the film's own surviving prints carry: the
// gate's weave, the lamp's flicker and grain. `u.film`
// holds seconds, the frame shot, the waves' drawing and points to a pixel; `u.card2.y` is 0 under Reduce Motion
// (no weave, no flicker).

fn card_sd(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
  let q = abs(p) - half_size + vec2<f32>(r);
  return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}


// The close view's held background, filling the frame as the film's close shots do: a flat grey wash of sky
// over a level horizon (`horizon`), and below it the same net of long pen lines the
// chart's sea is drawn with, seen from a few feet above the water, rolling through the cycle's drawing `k`.
fn close_sea(px: vec2<f32>, horizon: f32, k: f32, ppp: f32) -> f32 {
  let h = u.cam.z;
  // the sky one flat wash laid with a full brush, a shade darker than the sea, its clouds in pen on the cel
  // (`closeup.rs`); only the brush's edge along the horizon a little lighter
  var s = 0.74;
  s = mix(s, 0.84, (1.0 - smoothstep(0.0, 14.0 * ppp, horizon - px.y)) * 0.5);
  // (the sea worked out everywhere, so its derivatives stay in uniform control flow)
  // the water seen in perspective: depth from the height under the horizon, across from the side
  let dy = max(px.y - horizon, 0.5);
  let kk = GAP * (h * 0.6) * (h * 0.6) / (40.0 * ppp);
  let a = kk / dy;
  let b = (px.x - u.cam.y * 0.5) * a / (h * 0.6);
  let near = clamp(dy / (h - horizon), 0.0, 1.0);
  let pen = mix(0.6, 1.7, near);
  let ph = k / 16.0;
  let one = family(b, a, 1.0, ph, k, pen, 1.0);
  let two = family(b, a, -1.0, ph + 0.37, k, pen, 1.0);
  let line = max(one, two * 0.85);
  // the water's paper flat out to the horizon: no haze laid toward it, the distance told by the pen alone
  let sea = 0.90 - (fbm(px * 0.003) - 0.5) * 0.02;
  return select(mix(sea, 0.22, line * 0.85), s, px.y < horizon);
}

// The note's sheet: laid paper's grey-white on the film's stock, its fibres and a foxed spot or two, its torn
// edge, the two creases it was rolled with, and its shadow on what lies under it.
fn paper(px: vec2<f32>, under: f32, open: f32, ppp: f32) -> f32 {
  let half_size = u.card.zw * (0.35 + 0.65 * open);
  let rag = (fbm(px * 0.05 + u.card2.z) - 0.5) * 10.0 * ppp + (noise2(px * 0.4) - 0.5) * 1.5 * ppp;
  let p = px - u.card.xy;
  let sd = card_sd(p, half_size, 3.0 * ppp) + rag;
  let fade = smoothstep(0.0, 0.25, open);
  let shadow_sd = card_sd(p - vec2<f32>(7.0, 12.0) * ppp, half_size, 3.0 * ppp) + rag;
  var g = under * (1.0 - 0.35 * fade * (1.0 - smoothstep(-6.0 * ppp, 14.0 * ppp, shadow_sd)));
  let fill = 1.0 - smoothstep(-1.0 * ppp, 0.8 * ppp, sd);
  let fibres = (noise2(vec2<f32>(px.x * 0.6, px.y * 0.08)) - 0.5) * 0.035
             + (fbm(px * 0.006 + 4.0) - 0.5) * 0.08;
  let fox = smoothstep(0.72, 0.8, fbm(px * 0.012 + 9.0)) * 0.08;
  var sheet = 0.86 + fibres - fox;
  // the creases of the roll: a fold catching the light, its far side in shade
  for (var c = 1; c < 3; c++) {
    let y = u.card.y - half_size.y + half_size.y * 2.0 * f32(c) / 3.0 + (noise2(vec2<f32>(px.x * 0.004, f32(c))) - 0.5) * 6.0 * ppp;
    let dy = px.y - y;
    sheet = sheet + 0.04 * (1.0 - smoothstep(0.0, 2.0 * ppp, abs(dy + 1.2 * ppp)))
                  - 0.07 * (1.0 - smoothstep(0.0, 3.0 * ppp, abs(dy - 1.5 * ppp)));
  }
  // the torn edge a little darker, where the paper is thin and the dirt gets in
  sheet = sheet - 0.12 * (1.0 - smoothstep(-5.0 * ppp, 0.0, sd));
  return mix(g, sheet, fill * fade);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let ppp = u.film.w;
  let frame = u.film.y;
  let motion = u.card2.y;
  // the gate's weave: the film sits a little differently in the gate each frame
  let weave = (vec2<f32>(hash2(vec2<f32>(frame, 1.0)), hash2(vec2<f32>(frame, 2.0))) - 0.5)
            * vec2<f32>(1.0, 1.8) * ppp * motion
            + vec2<f32>(0.0, sin(u.film.x * 0.7) * 0.8 * ppp * motion);
  let px = i.uv * u.cam.yz + weave;
  let uv = px / u.cam.yz;
  // the stand's camera trucked in on the held artwork (`u.spare2`: the point it centres, how near): the
  // background and the waves' drawings magnified, the cels inked for the nearer camera already
  let lens = u.spare2;
  let zoom = max(lens.z, 1.0);
  let art = (lens.xy + (px - u.cam.yz * 0.5) / zoom) / u.cam.yz;
  var g = textureSampleLevel(t0, samp, art, 0.0).r;
  // the sea's cel: the bottles and their tracks (premultiplied)
  var cel = textureSampleLevel(t5, samp, uv, 0.0);
  // the waves' drawing due now
  let k = u.film.z;
  let sheet = floor(k / 4.0);
  let ch = i32(k - sheet * 4.0);
  var w = vec4<f32>(0.0);
  if (sheet < 0.5) { w = textureSampleLevel(t1, samp, art, 0.0); }
  else if (sheet < 1.5) { w = textureSampleLevel(t2, samp, art, 0.0); }
  else if (sheet < 2.5) { w = textureSampleLevel(t3, samp, art, 0.0); }
  else { w = textureSampleLevel(t4, samp, art, 0.0); }
  let line = w[ch];
  // magnified by the truck the pen's lines would thicken: they are laid lighter, as a nearer drawing's would be
  g = mix(g, 0.30, line * 0.8 / sqrt(zoom));
  // a close view filling the frame: its own held background, the cel shot over it
  if (u.spare1.x > 0.5) {
    g = close_sea(px, u.spare1.y, k, ppp);
  }
  g = cel.r + (1.0 - cel.a) * g;
  // the note: a sheet of paper unrolled, its edge torn, the creases of the roll across it, its shadow on the sea
  let open = u.card2.x;
  if (open > 0.001) {
    g = paper(px, g, open, ppp);
  }
  // the note's cel over the paper (premultiplied)
  let note = textureSampleLevel(t6, samp, uv, 0.0);
  g = note.r + (1.0 - note.a) * g;
  // the iris (`u.spare0`: its centre, radius, on), as silent films open on and close down to what matters
  if (u.spare0.w > 0.5) {
    let r = u.spare0.z;
    let soft = max(r * 0.08, 6.0 * ppp);
    g = mix(g, 0.03, smoothstep(r - soft, r, length(px - u.spare0.xy)));
  }
  // the print: a little contrast, the lamp's flicker, the grain, the lens's fall-off
  g = clamp((g - 0.5) * 1.12 + 0.5, 0.0, 1.0);
  let flick = 1.0 + (hash2(vec2<f32>(frame, 9.0)) - 0.5) * 0.05 * motion;
  let gp = floor(i.uv * u.cam.yz / max(1.2 * ppp, 1.0));
  // light enough that the land's black and the paper's white stay two things under it
  let grain = (hash2(gp + vec2<f32>(frame * 1.37, frame * 0.71)) - 0.5) * 0.055
            + (noise2(gp * 0.5 + frame) - 0.5) * 0.03;
  // the close view's flat washes take the stock's grain more quietly than the chart's busy drawing, and the
  // land's black more quietly still, so it reads as solid ink and not as noise
  let dark = 1.0 - smoothstep(0.12, 0.4, g);
  g = g * flick + grain * mix(1.0, 0.6, step(0.5, u.spare1.x)) * mix(1.0, 0.5, dark);
  let c = i.uv - 0.5;
  g = g * (1.0 - dot(c, c) * 0.55);
  // no scratches and no dust: on the land's black a thin pale line held for frames reads as a seam in the
  // picture, and a square fleck on the flat sky as a stray pixel, not as the print's wear, so the print keeps
  // its grain, flicker and weave only
  g = clamp(g, 0.0, 1.0);
  return vec4<f32>(g, g, g, 1.0);
}
