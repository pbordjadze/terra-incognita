// The puppets' cut pieces: each a piece of the photographed beetle (the sheet in `tex`), laid on the
// screen as a parallelogram at its depth, the cut kept where the sheet's alpha says beetle, the lamp's
// light on it as a shade.

struct S {
  // the screen's pixel of the piece's first corner, its depth, its shade
  @location(0) o: vec4<f32>,
  // the screen's edges of the piece (px): along the sheet's x, then its y
  @location(1) ax: vec4<f32>,
  // the sheet's rectangle (0..1)
  @location(2) uv: vec4<f32>,
};
struct SO {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) shade: f32,
};

@vertex fn vs_sprite(@builtin(vertex_index) vi: u32, s: S) -> SO {
  let c = array<vec2<f32>, 6>(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0))[vi];
  let px = s.o.xy + s.ax.xy * c.x + s.ax.zw * c.y;
  var o: SO;
  o.pos = vec4<f32>(px.x / u.size.x * 2.0 - 1.0, 1.0 - px.y / u.size.y * 2.0, clamp(s.o.z, 0.0, 1.0), 1.0);
  o.uv = mix(s.uv.xy, s.uv.zw, c);
  o.shade = s.o.w;
  return o;
}

@fragment fn fs_sprite(i: SO) -> @location(0) vec4<f32> {
  let c = textureSample(tex, samp, i.uv);
  if (c.a < 0.5) { discard; }
  return vec4<f32>(c.rgb * i.shade, 1.0);
}
