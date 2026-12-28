// The cels: flat paint, and ink lines softened over a pixel at their edges (cel.rs).

struct U { size: vec2<f32>, ppp: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;

struct VI {
  @location(0) pos: vec2<f32>,
  @location(1) line: vec2<f32>,
  @location(2) col: vec4<f32>,
};
struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) line: vec2<f32>,
  @location(1) col: vec4<f32>,
};

@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  let c = v.pos / u.size * 2.0 - 1.0;
  o.pos = vec4<f32>(c.x, -c.y, 0.0, 1.0);
  o.line = v.line;
  o.col = v.col;
  return o;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  var a = 1.0;
  if (i.line.y > 0.0) {
    a = clamp(i.line.y - abs(i.line.x) + 0.5, 0.0, 1.0);
  }
  return i.col * a;
}
