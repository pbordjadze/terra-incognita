// The lamp's light through the water onto the white screen under the tank. Every vertex is a ray from the
// point lamp through the water's surface (two each way through each cell, the surface between the cells a
// smooth spline): refracted by the surface's slope (and, faintly, by the glass domes under the water,
// already in each cell's bend), it lands a little aside, and the light it carries spreads over the area
// its patch now covers. Where crests gather the rays the light piles up in bright lines; between
// them it thins. Overlapping triangles add (the blend), so folds of light sum as they do on the paper.

struct U {
  // the grid (cells, the margin included), the margin, pixels a cell on the target
  grid: vec2<f32>,
  margin: f32,
  cell: f32,
  // the target (px), how far a fold's light is held from a point, and rays a cell each way
  size: vec2<f32>,
  held: f32,
  sub: f32,
  // the lamp's height over the screen's middle (px)
  lamp: f32,
  pad0: f32,
  pad1: f32,
  pad2: f32,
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

// the cubic B-spline's weights at t, their slopes and their curvatures
fn bw(t: f32) -> vec4<f32> {
  let s = 1.0 - t;
  return vec4<f32>(s * s * s, 3.0 * t * t * t - 6.0 * t * t + 4.0, -3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0, t * t * t) / 6.0;
}
fn bd(t: f32) -> vec4<f32> {
  let s = 1.0 - t;
  return vec4<f32>(-s * s, 3.0 * t * t - 4.0 * t, -3.0 * t * t + 2.0 * t + 1.0, t * t) * 0.5;
}
fn bc(t: f32) -> vec4<f32> {
  return vec4<f32>(1.0 - t, 3.0 * t - 2.0, 1.0 - 3.0 * t, t);
}

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  // the rays run in strips, two rows of them a strip, SUB to a cell each way, each strip's ends doubled
  // so the strips join by triangles of no area
  let sub = u.sub;
  let w = u32((u.grid.x - 1.0) * sub) + 1u;
  let per = 2u * w + 2u;
  let row = vi / per;
  let j = vi % per;
  var f = vec2<u32>(j / 2u, row + (j % 2u));
  if (j == 2u * w) { f = vec2<u32>(w - 1u, row + 1u); }
  if (j == 2u * w + 1u) { f = vec2<u32>(0u, row + 1u); }
  // where this ray comes through, in cells' middles; the cells round it and how far between them
  let x = vec2<f32>(f) / sub;
  let b = vec2<i32>(floor(x));
  let t = x - floor(x);
  let wx = bw(t.x);
  let wy = bw(t.y);
  let dx = bd(t.x);
  let dy = bd(t.y);
  let cx = bc(t.x);
  let cy = bc(t.y);
  // the surface between the cells, smooth to its curvature: its slope (where the ray lands) and how that
  // slope stretches or squeezes the ray's patch (the Jacobian of where the rays land)
  var gx = 0.0;
  var gy = 0.0;
  var hxx = 0.0;
  var hyy = 0.0;
  var hxy = 0.0;
  var wall = 0.0;
  for (var m = 0; m < 4; m++) {
    for (var k = 0; k < 4; k++) {
      let c = cellv(b + vec2<i32>(k - 1, m - 1));
      // (each cell: the bend it gives a ray, `lamp.rs`, and its shell)
      let l = c.x;
      gx += dx[k] * wy[m] * l;
      gy += wx[k] * dy[m] * l;
      hxx += cx[k] * wy[m] * l;
      hyy += wx[k] * cy[m] * l;
      hxy += dx[k] * dy[m] * l;
      // a shell stops its rays: its shadow, between the cells
      if ((k == 1 || k == 2) && (m == 1 || m == 2)) {
        let lx = select(t.x, 1.0 - t.x, k == 1);
        let ly = select(t.y, 1.0 - t.y, m == 1);
        wall += lx * ly * c.y;
      }
    }
  }
  let det = (1.0 + hxx) * (1.0 + hyy) - hxy * hxy;
  let at = (x + vec2<f32>(0.5, 0.5) + vec2<f32>(gx, gy) - vec2<f32>(u.margin, u.margin)) * u.cell;
  // a point lamp: the paper further from under it is lit more slantwise and from further off
  let r = (at - u.size * 0.5) / u.lamp;
  let fall = pow(1.0 + dot(r, r), -1.5);
  let shade = clamp(1.0 - wall, 0.0, 1.0);
  var o: VO;
  o.pos = vec4<f32>(at.x / u.size.x * 2.0 - 1.0, 1.0 - at.y / u.size.y * 2.0, 0.0, 1.0);
  // (a fold's light held to some four and a half times the even light, smoothly: a line, never a point)
  o.light = fall * shade / sqrt(det * det + u.held);
  return o;
}

@fragment
fn fs_main(v: VO) -> @location(0) vec4<f32> {
  return vec4<f32>(v.light, 0.0, 0.0, 1.0);
}
