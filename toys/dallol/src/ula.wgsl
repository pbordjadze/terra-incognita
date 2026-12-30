// The ULA: each pixel of the glass read out of the display file as the Ferranti chip read it, by the
// interleaved address, the cell's attribute byte, FLASH swapping ink and paper every 16 frames; and
// outside the 256x512 picture, the border, one colour a raster line, as the program last wrote it to
// port 254 when the beam passed.

struct U { size: vec2<f32>, origin: vec2<f32>, scale: f32, flash: f32, lines: f32, pad: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var disp: texture_2d<u32>;
@group(0) @binding(2) var border: texture_2d<u32>;

struct VO { @builtin(position) pos: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); return o;
}

fn colour(c: u32, bright: u32) -> vec3<f32> {
  var v = 0.843;
  if (bright != 0u) { v = 1.0; }
  return vec3<f32>(f32((c >> 1u) & 1u), f32((c >> 2u) & 1u), f32(c & 1u)) * v;
}

fn byte_at(addr: u32) -> u32 {
  return textureLoad(disp, vec2<i32>(i32(addr & 31u), i32(addr >> 5u)), 0).r;
}

@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let p = floor(i.pos.xy);
  let q = floor((p - u.origin) / u.scale);
  if (q.x >= 0.0 && q.y >= 0.0 && q.x < 256.0 && q.y < 512.0) {
    let x = u32(q.x);
    let y = u32(q.y);
    let addr = ((y >> 6u) << 11u) | ((y & 7u) << 8u) | ((y & 0x38u) << 2u) | (x >> 3u);
    let bit = (byte_at(addr) >> (7u - (x & 7u))) & 1u;
    let a = byte_at(16384u + (y >> 3u) * 32u + (x >> 3u));
    var on = bit;
    if ((a & 0x80u) != 0u && u.flash > 0.5) { on = 1u - bit; }
    var c = (a >> 3u) & 7u;
    if (on != 0u) { c = a & 7u; }
    return vec4<f32>(colour(c, (a >> 6u) & 1u), 1.0);
  }
  let line = u32(clamp(floor(p.y / max(u.scale, 1.0)), 0.0, u.lines - 1.0));
  let b = textureLoad(border, vec2<i32>(i32(line & 63u), i32(line >> 6u)), 0).r;
  return vec4<f32>(colour(b & 7u, 0u), 1.0);
}
