// The dyes brushed through the stencils onto the print (stencil.wgsl): the stencil sheet read a pixel
// at a time; the blend multiplies it into the print, twice over, so the sheet's neutral 0.5 leaves it be.

@group(0) @binding(0) var sheet: texture_2d<f32>;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  return vec4<f32>(textureLoad(sheet, vec2<i32>(fc.xy), 0).rgb, 1.0);
}
