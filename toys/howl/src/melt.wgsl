// The heat gun between two frames: the hot air goes over the last frame's wax figures and they run: pushed a
// few pixels along the air's way (a slow, swirling field that keeps its course from frame to frame, so a
// figure that moves leaves a smear behind it), spread, and its thick body mostly lifted off, so the next
// frame is painted into the remains of the last ("you have a drawing, then you completely destroy it"),
// and the thin film left behind stays a while, sunk into the wax under it.
struct M { size: vec2<f32>, frame: f32, keep: f32, heat: f32, unit: f32, _a: f32, _b: f32 };
@group(0) @binding(0) var<uniform> u: M;
@group(0) @binding(1) var last: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let t = 1.0 / u.size;
  let k = max(u.unit, 0.2);
  // the air's way: a steady push from the gun (low on the left, aimed up and across) and its swirl
  let q = px / (46.0 * k);
  let slow = u.frame * 0.045;
  let swirl = vec2(noise2(q + vec2(slow, 1.7)), noise2(q + vec2(4.3, slow))) - 0.5;
  let flow = (vec2(0.55, -0.20) + swirl * 1.6) * u.heat * 1.9 * k;
  let uv = i.uv - flow * t;
  let r = (0.9 + 0.8 * u.heat) * k;
  let c = textureSampleLevel(last, samp, uv, 0.0) * 0.36
    + (textureSampleLevel(last, samp, uv + vec2(t.x * r, 0.0), 0.0)
     + textureSampleLevel(last, samp, uv - vec2(t.x * r, 0.0), 0.0)
     + textureSampleLevel(last, samp, uv + vec2(0.0, t.y * r), 0.0)
     + textureSampleLevel(last, samp, uv - vec2(0.0, t.y * r), 0.0)) * 0.16;
  // thick wax runs: most of a figure's body is lifted with the gun and spread, so the next frame is
  // painted into its remains; the thin film it leaves has sunk into the palm wax under it and stays, a
  // stain that fades over a second or two, drifting on with the air: so each figure bleeds into the
  // ground behind it as it moves, and a howl's line, no longer repainted, melts away slowly
  let thick = smoothstep(0.12, 0.9, c.a);
  let keep = clamp(mix(0.92, u.keep, thick) / max(0.6 + 0.4 * u.heat, 0.3), 0.0, 0.94);
  var o = c * keep;
  // (a keep below zero: the board scraped clean for a new picture)
  if (u.keep < 0.0) { o = vec4(0.0); }
  // a film too thin to see is lifted off with the rest
  if (o.a < 0.012) { o = vec4(0.0); }
  return o;
}
