// The camera: each frame the held background (t0), the waves' drawing of the cycle that is due (t1..t4, four
// drawings to a picture, one in each channel) and the cel of the moment (t5: the bottles, their tracks, the
// note's ink, drawn in black and white India ink) laid one on another under the lens and shot onto black-and-white
// stock. The print carries what the film's own surviving prints carry: the gate's weave, the lamp's flicker,
// grain, a scratch now and then, dust. `u.film` holds seconds, the frame shot, the waves' drawing and points to a
// pixel; `u.card2.y` is 0 under Reduce Motion (no weave, no flicker).

fn card_sd(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
  let q = abs(p) - half_size + vec2<f32>(r);
  return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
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
  var g = textureSampleLevel(t0, samp, uv, 0.0).r;
  // the sea's cel: the bottles and their tracks (premultiplied)
  let cel = textureSampleLevel(t5, samp, uv, 0.0);
  // the waves' drawing due now
  let k = u.film.z;
  let sheet = floor(k / 4.0);
  let ch = i32(k - sheet * 4.0);
  var w = vec4<f32>(0.0);
  if (sheet < 0.5) { w = textureSampleLevel(t1, samp, uv, 0.0); }
  else if (sheet < 1.5) { w = textureSampleLevel(t2, samp, uv, 0.0); }
  else if (sheet < 2.5) { w = textureSampleLevel(t3, samp, uv, 0.0); }
  else { w = textureSampleLevel(t4, samp, uv, 0.0); }
  let line = w[ch];
  g = mix(g, 0.36, line * 0.8);
  g = cel.r + (1.0 - cel.a) * g;
  // the note: a card like the film's titles, black, its edge torn soft, a pale rule inside
  let open = u.card2.x;
  if (open > 0.001) {
    let p = px - u.card.xy;
    let rag = (fbm(px * 0.02 + u.card2.z) - 0.5) * 14.0 * ppp;
    let sd = card_sd(p, u.card.zw * (0.35 + 0.65 * open), 18.0 * ppp) + rag;
    let fill = 1.0 - smoothstep(-1.0 * ppp, 1.5 * ppp, sd);
    let paper = 0.07 + (fbm(px * 0.01) - 0.5) * 0.05;
    g = mix(g, paper, fill * smoothstep(0.0, 0.25, open));
    let rule = 1.0 - smoothstep(0.4 * ppp, 1.2 * ppp, abs(sd + 11.0 * ppp - rag));
    g = mix(g, 0.75, rule * smoothstep(0.6, 1.0, open) * 0.6);
  }
  // the note's cel over the card (premultiplied)
  let note = textureSampleLevel(t6, samp, uv, 0.0);
  g = note.r + (1.0 - note.a) * g;
  // an iris, as the film's own close on what matters: black all round a circle
  let iris = u.spare0;
  if (iris.w > 0.001) {
    let r = length(px - iris.xy);
    let edge = 14.0 * ppp;
    let shut = smoothstep(iris.z - edge, iris.z + edge, r + (fbm(px * 0.03) - 0.5) * edge);
    g = mix(g, 0.03, shut * iris.w);
  }
  // the print: a little contrast, the lamp's flicker, the grain, the lens's fall-off
  g = clamp((g - 0.5) * 1.12 + 0.5, 0.0, 1.0);
  let flick = 1.0 + (hash2(vec2<f32>(frame, 9.0)) - 0.5) * 0.07 * motion;
  let gp = floor(i.uv * u.cam.yz / max(1.2 * ppp, 1.0));
  let grain = (hash2(gp + vec2<f32>(frame * 1.37, frame * 0.71)) - 0.5) * 0.11
            + (noise2(gp * 0.5 + frame) - 0.5) * 0.06;
  g = g * flick + grain;
  let c = i.uv - 0.5;
  g = g * (1.0 - dot(c, c) * 0.55);
  // a scratch down the frame now and then, and dust
  let sx = hash2(vec2<f32>(floor(frame / 3.0), 4.0));
  let scratch = step(0.72, hash2(vec2<f32>(floor(frame / 3.0), 5.0)))
              * (1.0 - smoothstep(0.3 * ppp, 0.9 * ppp, abs(i.uv.x * u.cam.y - sx * u.cam.y)));
  g = mix(g, 0.92, scratch * 0.45 * motion);
  let dp = floor(i.uv * u.cam.yz / (3.0 * ppp));
  let dust = step(0.99985, hash2(dp + vec2<f32>(frame * 3.1, frame * 1.9)));
  g = mix(g, select(0.05, 0.95, hash2(dp + frame) > 0.5), dust * motion);
  g = clamp(g, 0.0, 1.0);
  return vec4<f32>(g, g, g, 1.0);
}
