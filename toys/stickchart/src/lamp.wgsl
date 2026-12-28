// The lamp's light through the water onto the white screen under the tank. Every vertex is a ray from the
// point lamp through one cell of the water's surface: refracted by the surface's slope (and, faintly, by
// the glass domes under the water), it lands a little aside, and the light it carries spreads over the
// area its cell now covers. Where crests gather the rays the light piles up in bright lines; between
// them it thins. Overlapping triangles add (the blend), so folds of light sum as they do on the paper.

struct U {
  // the grid (cells, the margin included), the margin, pixels a cell on the target
  grid: vec2<f32>,
  margin: f32,
  cell: f32,
  // the target (px), how far the screen lies under the water (cells) and the domes' bend
  size: vec2<f32>,
  fall: f32,
  glass: f32,
  // the lamp's height over the screen's middle (px), and its brightness
  lamp: f32,
  bright: f32,
  pad: vec2<f32>,
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var water: texture_2d<f32>;

struct VO {
  @builtin(position) pos: vec4<f32>,
  @location(0) light: f32,
};

fn cellv(i: vec2<i32>) -> vec4<f32> {
  let n = vec2<i32>(u.grid) - vec2<i32>(1, 1);
  return textureLoad(water, clamp(i, vec2<i32>(0, 0), n), 0);
}

// the bend a cell gives a ray: the water's height, and the domes of glass (1 - depth) more weakly
// (the water heaped up against a shell, twice the swell's height and more, bends a little less than its
// height would: a lens that overfocused there folded the light into flat slabs with hard edges)
fn lens(c: vec4<f32>) -> f32 {
  let h = c.x / sqrt(1.0 + c.x * c.x * 0.3);
  return h * u.fall + (1.0 - c.z) * u.glass;
}

// a neighbour's bend, or this cell's own where the neighbour is shell (no water there to bend by)
fn near(c: vec4<f32>, own: f32, i: vec2<i32>) -> f32 {
  let n = cellv(i);
  return select(lens(n), own, n.y > 0.99);
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let nx = u32(u.grid.x);
  let i = vec2<i32>(i32(vi % nx), i32(vi / nx));
  let c = cellv(i);
  let l = lens(c);
  let e = near(c, l, i + vec2<i32>(1, 0));
  let w = near(c, l, i - vec2<i32>(1, 0));
  let s = near(c, l, i + vec2<i32>(0, 1));
  let n = near(c, l, i - vec2<i32>(0, 1));
  let se = near(c, l, i + vec2<i32>(1, 1));
  let nw = near(c, l, i - vec2<i32>(1, 1));
  let ne = near(c, l, i + vec2<i32>(1, -1));
  let sw = near(c, l, i + vec2<i32>(-1, 1));
  // the ray lands uphill of where it came through (a crest is a burning glass): its shift, and how that
  // shift stretches or squeezes the cell (the Jacobian of where the rays land)
  // a ray through the shell itself goes nowhere: it stays put, dark
  let solid = c.y > 0.99;
  let shift = select(vec2<f32>(e - w, s - n) * 0.5, vec2<f32>(0.0), solid);
  let hxx = e - 2.0 * l + w;
  let hyy = s - 2.0 * l + n;
  let hxy = (se + nw - ne - sw) * 0.25;
  let det = select((1.0 + hxx) * (1.0 + hyy) - hxy * hxy, 1.0, solid);
  let at = (vec2<f32>(i) + vec2<f32>(0.5, 0.5) + shift - vec2<f32>(u.margin, u.margin)) * u.cell;
  // a point lamp: the paper further from under it is lit more slantwise and from further off
  let r = (at - u.size * 0.5) / u.lamp;
  let fall = pow(1.0 + dot(r, r), -1.5);
  // a shell stops its rays: its shadow
  let shade = 1.0 - c.y;
  var o: VO;
  o.pos = vec4<f32>(at.x / u.size.x * 2.0 - 1.0, 1.0 - at.y / u.size.y * 2.0, 0.0, 1.0);
  // (a fold's light held to some nine times the even light, smoothly: a thin line, never a point)
  o.light = u.bright * fall * shade / sqrt(det * det + 0.012);
  return o;
}

@fragment
fn fs_main(v: VO) -> @location(0) vec4<f32> {
  return vec4<f32>(v.light, 0.0, 0.0, 1.0);
}
