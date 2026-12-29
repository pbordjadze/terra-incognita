// The background painting, printed once: a sheet of watercolour paper drawn on in wax (paraffin, and wax
// crayons in colours) where it should be light, then washed over with dark watercolour inks, the wax
// resisting them. What comes from the process:
//   the paper's tooth: wax catches on its peaks first, so a light rubbing leaves the hollows bare;
//   a crayon pressed hard fills the tooth solid; only its lighter edge and a light rubbing catch on peaks;
//   the ink: soaks the bare paper, pools darker in the hollows (granulation), gathers in a dark rim at a
//     wash's edge as it dries, runs off the wax and pools in a dark ring round each stroke;
//   the ink is transparent: a filter over the paper, never paint over it.
// t0: the wax (premultiplied: its crayon's colour and how hard it was rubbed); t1: the inks (premultiplied colour: what each ink lets through of white light).
// p0.x: pixels a point; p0.y: the paper's seed.

// cold-pressed watercolour paper: its grain a couple of points across (a hand's crayon catches on it in
// flecks that size, not in a fine speckle), with a coarser lie of the sheet under it
fn tooth(q: vec2<f32>, sd: f32) -> f32 {
  return noise2(q * 0.42 + vec2<f32>(sd * 13.0, sd * 7.0)) * 0.5
       + noise2(q * 0.15 + vec2<f32>(sd * 3.0, 11.0)) * 0.3
       + noise2(q * 0.9 + vec2<f32>(5.0, sd * 17.0)) * 0.2;
}

fn backdrop(px: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let ppp = max(u.p0.x, 1.0);
  let q = px / ppp;
  let h = tooth(q, u.p0.y);
  let wx = textureSample(t0, samp, uv);
  // a hard stroke's wax is solid: the tooth shows only where the hand pressed lightly
  let wax = clamp(wx.a * 1.3, 0.0, 1.2);
  // the wax nearby: ink that ran off it lies round its edge, a pool a couple of points wide
  let ow = vec2<f32>(3.2 * ppp) / u.size;
  let wnear = (textureSample(t0, samp, uv + vec2<f32>(ow.x, 0.0)).a
             + textureSample(t0, samp, uv - vec2<f32>(ow.x, 0.0)).a
             + textureSample(t0, samp, uv + vec2<f32>(0.0, ow.y)).a
             + textureSample(t0, samp, uv - vec2<f32>(0.0, ow.y)).a
             + textureSample(t0, samp, uv + ow * 0.7).a
             + textureSample(t0, samp, uv - ow * 0.7).a
             + textureSample(t0, samp, uv + vec2<f32>(ow.x, -ow.y) * 0.7).a
             + textureSample(t0, samp, uv + vec2<f32>(-ow.x, ow.y) * 0.7).a) * 0.125;
  let pool = clamp((wnear - wx.a) * 2.2, 0.0, 0.9);
  let crayon = wx.rgb / max(wx.a, 0.001);
  let ink = textureSample(t1, samp, uv);
  let o = vec2<f32>(3.5 * ppp) / u.size;
  let near = (textureSample(t1, samp, uv + vec2<f32>(o.x, 0.0)).a
            + textureSample(t1, samp, uv - vec2<f32>(o.x, 0.0)).a
            + textureSample(t1, samp, uv + vec2<f32>(0.0, o.y)).a
            + textureSample(t1, samp, uv - vec2<f32>(0.0, o.y)).a) * 0.25;
  let a = ink.a;
  let col = ink.rgb / max(a, 0.001);
  // the tooth's height spread to 0..1: a rubbing of strength w covers its highest w of it
  let hn = clamp((h - 0.5) * 3.2 + 0.5, 0.0, 1.0);
  let dep = smoothstep(1.0 - wax, 1.0 - wax + 0.12, hn);
  let edge = clamp((a - near) * 2.5, 0.0, 0.5);
  // a wash is uneven: the brush loaded and running dry across it
  let lay = 0.8 + 0.4 * noise2(q * 0.03 + vec2<f32>(u.p0.y, 3.0));
  // tide lines: where a wash dried unevenly its pigment was pushed into a dark line (a bloom's edge)
  let tn = noise2(q * 0.014 + vec2<f32>(7.0, u.p0.y * 2.0)) * 0.7 + noise2(q * 0.05 + vec2<f32>(u.p0.y, 9.0)) * 0.3;
  let tide = 1.0 - smoothstep(0.0, 0.018, abs(tn - 0.52));
  let take = a * (1.0 - 0.95 * dep) * (0.72 + 0.5 * (1.0 - h) + edge + 0.45 * tide + pool) * lay;
  let paper = vec3<f32>(0.96, 0.93, 0.85) * (0.95 + 0.05 * h);
  var c = paper * mix(vec3<f32>(1.0), col, clamp(take, 0.0, 1.0));
  // where it pooled past one layer, a second layer's darkness
  c = c * mix(vec3<f32>(1.0), col, clamp(take - 1.0, 0.0, 0.8));
  // the wax where it took: the crayon's own colour on the paper's peaks, a waxy sheen
  let waxed = paper * crayon * (0.88 + 0.12 * hn);
  c = mix(c, waxed, dep);
  return vec4<f32>(c, 1.0);
}
