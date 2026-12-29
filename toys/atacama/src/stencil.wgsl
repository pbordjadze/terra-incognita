// The stencils: colour laid on the finished print through hand-cut stencils, one colour a stencil, as
// Pathé coloured its prints (each frame's flowers cut out of a stencil film, the dye brushed through
// them). `vs_dye`/`fs_dye` cut the stencils (each head's colour, laid near to far so a nearer flower's
// stencil covers a farther one's, on a sheet of neutral 0.5); `vs_main`/`fs_main` brush the dyes
// through onto the print, multiplying (twice the sheet: 0.5 leaves the print as it was), so the drawn
// line stays black and the card's grain shows through the dye. u.off: the stencil's register, a
// little off and wandering from drawing to drawing, as the stencils sat on the print by hand.

struct U { size: vec2<f32>, off: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;

struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) col: vec4<f32>,
};

@vertex fn vs_dye(@location(0) p: vec2<f32>, @location(1) c: vec4<f32>) -> O {
  let q = (p + u.off) / u.size * 2.0 - 1.0;
  var o: O;
  o.pos = vec4<f32>(q.x, -q.y, 0.0, 1.0);
  o.col = c;
  return o;
}

@fragment fn fs_dye(o: O) -> @location(0) vec4<f32> {
  return o.col;
}
