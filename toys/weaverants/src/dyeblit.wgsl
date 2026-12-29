// The colourist's sheet of dye multiplied over the print (the blend multiplies; this only reads it).
@group(0) @binding(0) var dye: texture_2d<f32>;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let m = vec2<i32>(textureDimensions(dye)) - 1;
  return vec4<f32>(textureLoad(dye, clamp(vec2<i32>(fc.xy), vec2<i32>(0), m), 0).rgb, 1.0);
}
