// The furo pass: a lamp, a slide, a lens. (show.wgsl is prepended.)

@group(0) @binding(1) var lanterns: texture_2d<f32>;
@group(0) @binding(2) var scenery: texture_2d<f32>;
@group(0) @binding(3) var clamp_s: sampler;

// What the slide lets through at `s` (0..1 across and down the gate).
fn slide(f: F, s: vec2<f32>) -> vec3<f32> {
  let ground = vec3<f32>(0.0022, 0.0018, 0.0014);
  // a slide pushed across (panes side by side), or a long one pulled up (`x.w`)
  let down = f.x.w > 0.5;
  let along = select(f.s.x + s.x, f.s.x + s.y, down);
  let other = select(s.y, s.x, down);
  let uv = f.uv.xy + select(vec2<f32>(along * f.uv.z, other * f.uv.w), vec2<f32>(other * f.uv.z, along * f.uv.w), down);
  // both plates sampled (explicit levels: no derivatives, so no uniformity needed), the furo's own kept
  let a = textureSampleLevel(lanterns, clamp_s, uv, f.s.w).rgb;
  let b = textureSampleLevel(scenery, clamp_s, uv, f.s.w).rgb;
  let t = select(a, b, f.x.x > 0.5);
  let inside = along >= 0.0 && along <= f.x.y && other >= 0.0 && other <= 1.0;
  return select(ground, t, inside);
}

@fragment fn fs_furo(v: VF) -> @location(0) vec4<f32> {
  let f = u.furo[v.i];
  let q = v.q;
  // a single lens: the red and blue land a little apart toward the gate's edge
  let ca = f.x.z;
  let r = slide(f, (q * (1.0 + ca)) * 0.5 + 0.5).r;
  let g = slide(f, q * 0.5 + 0.5).g;
  let b = slide(f, (q * (1.0 - ca)) * 0.5 + 0.5).b;
  var t = vec3<f32>(r, g, b) + vec3<f32>(f.lamp.w);
  // the black ground's leak shows the gate only as a faint warm glow, rounded by the lens's falloff
  let d2 = dot(q, q);
  let vignette = max(1.0 - 0.32 * d2, 0.0);
  // the gate's edge, out of focus: soft, so the frame is never seen (the black ground's purpose, Willis)
  let gate = (1.0 - smoothstep(0.82, 1.0, abs(q.x))) * (1.0 - smoothstep(0.9, 1.0, abs(q.y)));
  // the cloth lowered over the lens from above: out of focus, so a soft dark edge comes down
  let s = q.y * 0.5 + 0.5;
  let edge = f.s.y * 1.4 - 0.2;
  let open = smoothstep(edge - 0.2, edge + 0.2, s);
  let light = t * f.lamp.rgb * (f.s.z * vignette * gate * open);
  return vec4<f32>(light * 0.5, 0.0);
}
