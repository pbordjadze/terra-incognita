// The hide on the screen: each piece laid flat against the cloth (or held off it, toward the lamp) lets
// through only the light its hide and dyes let through, so the shadows multiply: what reaches the audience is
// the lamp times the cloth times every piece in the way (`T`, the layer the pieces are laid into).

struct Laid {
  @location(0) pos: vec2<f32>,
  @location(1) ax: vec2<f32>,
  @location(2) ay: vec2<f32>,
  @location(3) uv: vec4<f32>,
  @location(4) look: vec2<f32>,
};

struct Screen { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> screen: Screen;
@group(1) @binding(0) var hide: texture_2d<f32>;
@group(1) @binding(1) var hide_s: sampler;

struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) look: vec2<f32>,
};

@vertex fn vs_piece(@builtin(vertex_index) vi: u32, l: Laid) -> VO {
  let c = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0),
                              vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(1.0, 1.0))[vi];
  let p = l.pos + l.ax * c.x + l.ay * c.y;
  var o: VO;
  o.pos = vec4<f32>(p.x / screen.size.x * 2.0 - 1.0, 1.0 - p.y / screen.size.y * 2.0, 0.0, 1.0);
  o.uv = l.uv.xy + (c * 0.5 + 0.5) * l.uv.zw;
  o.look = l.look;
  return o;
}

// look.x: the mip to read (a piece held off the cloth is out of focus); look.y: how much of its shadow
// falls (1 flat on the cloth, less as the lamp's light wraps round a piece held near it)
@fragment fn fs_piece(i: VO) -> @location(0) vec4<f32> {
  let t = textureSampleLevel(hide, hide_s, i.uv, i.look.x).rgb;
  return vec4<f32>(mix(vec3<f32>(1.0), t, i.look.y), 1.0);
}
