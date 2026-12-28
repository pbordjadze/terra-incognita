// The exposure: the negative takes the scene's light over seconds, not at once (Hill and Adamson's exposures
// ran from seconds to minutes), so what moves while the lens is open leaves a ghost and what stays is drawn
// sharp. Each frame adds its share of the light to what the negative has had (the share is the frame's time
// over the exposure's). Snow driving across the summit is a streak on it; cloud a veil.

@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var before: texture_2d<f32>;

@fragment fn fs_expose(i: VO) -> @location(0) vec4<f32> {
  let p = vec2<i32>(i.pos.xy);
  var e = textureLoad(scene, p, 0).r;
  let w = world_of(i.pos.xy);
  // cloud on the summit: the far land gone first, the cairn veiled
  let fog = u.weather.z;
  let drift = fbm(vec2<f32>(w.x * 0.6 - u.t.x * 0.35, w.y * 0.9));
  e = mix(e, 1.3, fog * (0.22 + 0.18 * drift));
  // snow driven on the wind: each flake a short streak across the time the lens was open
  let fall = u.weather.w;
  if (fall > 0.0) {
    let lean = u.print.z;
    let t = u.t.x;
    let q = vec2<f32>(w.x - w.y * lean, w.y) * vec2<f32>(26.0, 4.0) + vec2<f32>(-t * 60.0 * lean, t * 9.0);
    let c = cells(q);
    let flake = smoothstep(0.16, 0.0, c.x) * step(c.y, 0.5 * fall);
    e = mix(e, 1.35, flake * 0.8);
  }
  let old = textureLoad(before, p, 0).r;
  let k = u.t.w;
  let v = mix(old, e, k);
  return vec4<f32>(v, v, v, 1.0);
}
