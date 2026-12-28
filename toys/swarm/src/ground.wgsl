// The background painting, printed once: a sheet of watercolour paper rubbed with paraffin where it should
// stay light, then washed over with watercolour inks, the wax resisting them. What comes from the process:
//   the paper's tooth: wax catches on its peaks first, so a light rubbing leaves the hollows bare;
//   the ink: soaks the bare paper, pools darker in the hollows (granulation), gathers in a dark rim at a
//     wash's edge as it dries, and beads into the hollows inside the wax;
//   the ink is transparent: a filter over the paper, never paint over it.
// t0: the wax (alpha); t1: the inks (premultiplied colour: what each ink lets through of white light).
// p0.x: pixels a point; p0.y: the paper's seed.

fn tooth(q: vec2<f32>, sd: f32) -> f32 {
  return noise2(q * 1.7 + vec2<f32>(sd * 13.0, sd * 7.0)) * 0.5
       + noise2(q * 0.6 + vec2<f32>(sd * 3.0, 11.0)) * 0.3
       + noise2(q * 3.6 + vec2<f32>(5.0, sd * 17.0)) * 0.2;
}

fn backdrop(px: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let ppp = max(u.p0.x, 1.0);
  let q = px / ppp;
  let h = tooth(q, u.p0.y);
  let wax = textureSample(t0, samp, uv).a;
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
  let dep = smoothstep(1.0 - wax, 1.0 - wax + 0.18, hn);
  let edge = clamp((a - near) * 2.5, 0.0, 0.5);
  // a wash is uneven: the brush loaded and running dry across it
  let lay = 0.85 + 0.3 * noise2(q * 0.035 + vec2<f32>(u.p0.y, 3.0));
  let take = a * (1.0 - 0.92 * dep) * (0.72 + 0.5 * (1.0 - h) + edge) * lay;
  let paper = vec3<f32>(0.96, 0.93, 0.85) * (0.95 + 0.05 * h);
  var c = paper * mix(vec3<f32>(1.0), col, clamp(take, 0.0, 1.0));
  // where it pooled past one layer, a second layer's darkness
  c = c * mix(vec3<f32>(1.0), col, clamp(take - 1.0, 0.0, 0.8));
  return vec4<f32>(c, 1.0);
}
