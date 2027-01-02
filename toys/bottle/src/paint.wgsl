// The background, painted once and held under every cel, as a cel-shot film's background is: a flat grey wash
// of sky (its clouds are inked on the cel each drawing) down to a level horizon; the sea a
// pale void, faintly washed; the land in a dark wash with its edge dried ragged and pooled darker at the coast.
// t0 is the coast's cut (common.wgsl).

fn sky(px: vec2<f32>) -> f32 {
  // one flat wash laid with a full brush, a shade darker than the sea, its clouds in pen on the cel (`ink.rs`);
  // only the haze down at the horizon lighter
  let horizon = u.cam.w;
  let above = clamp((horizon - px.y) / max(horizon, 1.0), 0.0, 1.0);
  return mix(0.74, 0.81, 1.0 - smoothstep(0.0, 0.12, above));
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
