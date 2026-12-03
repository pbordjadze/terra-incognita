// The SAA5050 at work: each cell of the decoded page drawn on its 12 x 20 grid of half-dots and lines (a
// field's 10 lines and the other field's 10 between them). A character is its ROM's 5 x 9 dots, each two
// half-dots wide and two lines tall, from two half-dots in and two lines down, with the chip's character
// rounding: a half-dot is filled where two dots meet only at a corner. A mosaic is 2 x 3 blocks, the rows
// 6, 8 and 6 lines; separated, each block loses its left two half-dots and its lower two lines to the
// background. Flash shows the background in the off phase. The field: x the glyph (0..95 a character,
// 128 + blocks contiguous, 192 + blocks separated), y fg * 8 + bg, z flags (1 flash, 2 upper half, 4 lower).
// u.p0: x the flash phase (1 shown), y the rows.

fn colour(c: u32) -> vec3<f32> {
  return vec3<f32>(f32(c & 1u), f32((c >> 1u) & 1u), f32((c >> 2u) & 1u));
}

fn lit(ch: u32, c: i32, r: i32) -> bool {
  if (c < 0 || c > 4 || r < 0 || r > 8) { return false; }
  var w = ROM[ch * 2u];
  var row = r;
  if (r >= 6) { w = ROM[ch * 2u + 1u]; row = r - 6; }
  let bits = (w >> u32(row * 5)) & 31u;
  return ((bits >> u32(4 - c)) & 1u) == 1u;
}

fn alpha(ch: u32, sx: i32, sy: i32) -> bool {
  let x = sx - 2;
  let y = sy - 2;
  if (x < 0 || y < 0) { return false; }
  let c = x / 2;
  let r = y / 2;
  if (lit(ch, c, r)) { return true; }
  let dx = select(-1, 1, (x % 2) == 1);
  let dy = select(-1, 1, (y % 2) == 1);
  return lit(ch, c + dx, r) && lit(ch, c, r + dy) && !lit(ch, c + dx, r + dy);
}

fn mosaic(blocks: u32, separated: bool, sx: i32, sy: i32) -> bool {
  let bx = select(0, 1, sx >= 6);
  var by = 0;
  var ly = sy;
  var hgt = 6;
  if (sy >= 14) { by = 2; ly = sy - 14; } else if (sy >= 6) { by = 1; ly = sy - 6; hgt = 8; }
  let on = ((blocks >> u32(by * 2 + bx)) & 1u) == 1u;
  if (!separated) { return on; }
  let lx = sx - bx * 6;
  return on && lx >= 2 && ly < hgt - 2;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let cell = floor(px / vec2<f32>(12.0, 20.0));
  if (cell.y >= u.p0.y || cell.x >= 40.0) { return vec4<f32>(0.0, 0.0, 0.0, 1.0); }
  let v = fld(cell + vec2<f32>(0.5, 0.5));
  let glyph = u32(v.x + 0.5);
  let cols = u32(v.y + 0.5);
  let flags = u32(v.z + 0.5);
  let fg = colour(cols / 8u);
  let bg = colour(cols % 8u);
  let sx = i32(px.x - cell.x * 12.0);
  var sy = i32(px.y - cell.y * 20.0);
  if ((flags & 2u) != 0u) { sy = sy / 2; } else if ((flags & 4u) != 0u) { sy = 10 + sy / 2; }
  var on = false;
  if (glyph >= 128u) {
    on = mosaic(glyph & 63u, glyph >= 192u, sx, sy);
  } else {
    on = alpha(min(glyph, 95u), sx, sy);
  }
  if ((flags & 1u) != 0u && u.p0.x < 0.5) { on = false; }
  return vec4<f32>(select(bg, fg, on), 1.0);
}
