// The background, painted once and held under every cel, as a cel-shot film's background is: a grey wash sky
// with its clouds dragged in crayon on the cel's tooth, receding in perspective to a level horizon; the sea a
// pale void, faintly washed; the land in a dark wash with its edge dried ragged and pooled darker at the coast.
// t0 is the coast's cut (common.wgsl).

fn tooth(px: vec2<f32>) -> f32 {
  // the cel's rough surface, which takes crayon on its peaks only
  return noise2(px * 0.9) * 0.6 + noise2(px * 0.37 + 11.0) * 0.4;
}

fn sky(px: vec2<f32>) -> f32 {
  let horizon = u.cam.w;
  let above = clamp((horizon - px.y) / max(horizon, 1.0), 0.0, 1.0);
  // the cloud deck seen in perspective: the ray upward meets a plane of cloud above the camera
  let d = ray(px);
  let kk = 900.0 / max(d.z, 1e-5 * u.cam.x);
  let c = (u.eye.xy + d.xy * kk) * 0.0018;
  // streaks lie along the wind, from the south-west
  let w = vec2<f32>(c.x * 0.8 + c.y * 0.6, -c.x * 0.6 + c.y * 0.8);
  let streak = fbm(vec2<f32>(w.x * 0.35, w.y * 2.6));
  let body = smoothstep(0.42, 0.75, streak);
  let under = smoothstep(0.5, 0.78, fbm(vec2<f32>(w.x * 0.35, w.y * 2.6 + 0.35)));
  var g = mix(0.80, 0.60, pow(above, 0.7));
  // crayon: dragged white on the tooth's peaks, heavier in the cloud's body
  let t = tooth(px);
  g = g + body * 0.22 * smoothstep(0.25, 0.65, t + body * 0.4);
  g = g - under * (1.0 - body) * 0.10;
  // the haze down at the horizon
  g = mix(g, 0.83, smoothstep(0.92, 1.0, 1.0 - above) * 0.7);
  return clamp(g, 0.0, 1.0);
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.cam.yz;
  let h = hit(px);
  let ll = lonlat(h.xy);
  let near = clamp(1.0 - (px.y - u.cam.w) / (u.cam.z - u.cam.w), 0.0, 1.0); // 1 at the horizon
  // the sea: a pale void, a little greyer toward the viewer, with a broad wash laid unevenly
  let wash = fbm(h.xy * 0.0012) - 0.5;
  var g = mix(0.84, 0.90, near) + wash * 0.05;
  // the land: a dark wash, its edge dried ragged
  let uv = coast_uv(ll);
  var d = -40.0;
  if (all(uv >= vec2<f32>(0.0)) && all(uv <= vec2<f32>(1.0))) {
    d = shore_of(textureSampleLevel(t0, samp, uv, 0.0));
  }
  let fw = max(fwidth(d), 0.05);
  let rag = (fbm(px * 0.06) - 0.5) * 1.6 * fw + (noise2(h.xy * 0.02) - 0.5) * 0.8;
  let land = smoothstep(-0.6 * fw, 0.6 * fw, d + rag);
  let pool = (fbm(h.xy * 0.004 + 3.0) - 0.5) * 0.10;
  let edge = exp(-max(d, 0.0) / max(2.5 * fw, 0.6)) * 0.08;
  let ink = clamp(0.20 + pool - edge, 0.05, 0.4);
  g = mix(g, ink, land);
  // the far sea and shore greyed into the haze
  g = mix(g, 0.80, smoothstep(0.86, 1.0, near) * 0.6);
  // (the sky computed everywhere, so the sea's derivatives stay in uniform control flow)
  let s = sky(px);
  g = select(s, g, h.w > 0.0);
  return vec4<f32>(g, g, g, 1.0);
}
