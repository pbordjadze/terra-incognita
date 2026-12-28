// What the batik shows (cloth.rs): for each point, the dye bath it was last let into, as (n + 0.5) / 12
// in red (cloth.wgsl reads it into the threads). The storm's cell over the tea: the sky in indigo, the
// tower of cloud waxed early so it stays pale, lit from the left and dark at its base, its anvil spread
// at the top, the rain shaft on its western side; the tea's ridges below, brushed in green, in rows, with
// the estates' tall trees on the far ridge. u.p0 = (the core across, km; the updraft's strength 0..1;
// the cloud's height, km; the picture's half width, km); u.p1.x = how far its billows have risen, km.

const GROUND: f32 = 2.1;
const TOP: f32 = 13.2;
const BASE: f32 = 4.0;
const Y_GROUND: f32 = 0.80;
const Y_TOP: f32 = 0.03;

fn code(n: i32) -> vec4<f32> {
  return vec4<f32>((f32(n) + 0.5) / 12.0, 0.0, 0.0, 1.0);
}

fn scallop(z: f32, step: f32, seed: f32) -> f32 {
  let s = fract(z / step + seed);
  return sqrt(max(0.0, 1.0 - (2.0 * s - 1.0) * (2.0 * s - 1.0)));
}

// The cloud's half width at height z (km), from its core: a tower in billows, then the anvil.
fn half_width(z: f32, grown: f32) -> f32 {
  // the billows ride up the tower with the updraft (u.p1.x, km risen), as each new cloth is dyed
  let rise = z - u.p1.x;
  let tower = 0.95 + 0.15 * sin(rise * 0.9) + 0.32 * scallop(rise, 0.8, 0.3);
  let a = smoothstep(10.4, 12.3, z);
  let anvil = mix(tower, 3.9 + 0.25 * scallop(z, 0.5, 0.1), a);
  return anvil * (0.75 + 0.25 * grown);
}

fn cloud(x: f32, z: f32, core: f32, top: f32, grown: f32) -> i32 {
  let dx = x - core;
  // the overshooting top above the core, and the anvil's flat roof
  let dome = length(vec2<f32>(dx * 1.2, z - top)) < 0.75;
  let roof = top - 0.15 + 0.12 * scallop(x, 0.7, 0.6);
  let base = BASE + 0.18 * scallop(x, 0.55, 0.2);
  let hw = half_width(z, grown);
  let inside = (abs(dx) < hw && z > base && z < roof) || dome;
  if (!inside) {
    return -1;
  }
  // the dark base, the shaded east (right), the sunlit west
  if (z < base + 0.45 && abs(dx) < 3.0) {
    return 3;
  }
  let side = dx / max(hw, 0.1);
  if (side > 0.45) {
    return 2;
  }
  if (side < -0.55 || z > roof - 0.35 || dome) {
    return 0;
  }
  return 1;
}

fn sky(z: f32, x: f32) -> i32 {
  // the far hills of the Mau, low on the right
  let hill = GROUND + 0.55 + 0.35 * smoothstep(-1.0, 2.4, x) + 0.08 * sin(x * 3.1);
  if (z < hill) {
    return 3;
  }
  if (z < 11.0) {
    return 4;
  }
  return 5;
}

fn tea(uv: vec2<f32>, x: f32) -> i32 {
  // three ridges, far to near, each brushed a shade lighter, in rows along its curve
  let far = Y_GROUND + 0.006 * sin(x * 1.7 + 0.4);
  let mid = 0.855 + 0.02 * sin(x * 0.9 + 1.2);
  let near = 0.925 + 0.025 * sin(x * 0.7 - 0.6);
  var top = far;
  var base = 9;
  var rows = 140.0;
  if (uv.y > near) {
    top = near;
    base = 7;
    rows = 60.0;
  } else if (uv.y > mid) {
    top = mid;
    base = 8;
    rows = 90.0;
  }
  // the estates' tall trees on the far ridge: a trunk, a tall crown
  let i = floor(x * 1.3 + 0.3);
  if (fract(i * 0.618 + 0.2) > 0.3) {
    let aspect = u.size.x / u.size.y;
    let cx = ((i + 0.5 - 0.3) / 1.3 / (2.0 * u.p0.w) + 0.5);
    let h = 0.035 + 0.02 * fract(i * 0.371 + 0.5);
    let dx = (uv.x - cx) * aspect;
    let crown = length(vec2<f32>(dx / 0.010, (uv.y - (far - h)) / (h * 0.55)));
    let trunk = abs(dx) < 0.0018 && uv.y > far - h && uv.y < far + 0.01;
    if (crown < 1.0 || trunk) {
      return 11;
    }
  }
  // a path across the near ridge, the wax left on
  let path = abs(uv.y - (near + 0.03 + 0.05 * (x / 2.4))) < 0.0035;
  if (path && uv.y > near) {
    return 6;
  }
  let row = fract((uv.y - top) * rows + 0.12 * sin(x * 5.0));
  if (row < 0.36) {
    return base + 1;
  }
  return base;
}

fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let half = u.p0.w;
  let x = (uv.x - 0.5) * 2.0 * half;
  // tree crowns rise a little above the far ridge line
  if (uv.y > Y_GROUND - 0.06) {
    let t = tea(uv, x);
    if (uv.y > Y_GROUND + 0.006 * sin(x * 1.7 + 0.4) || t == 11) {
      return code(t);
    }
  }
  let z = GROUND + (Y_GROUND - uv.y) / (Y_GROUND - Y_TOP) * (TOP - GROUND);
  let c = cloud(x, z, u.p0.x, u.p0.z, u.p0.y);
  if (c >= 0) {
    return code(c);
  }
  // the rain and hail shaft, under the cloud's western side, in streaks
  let shaft = u.p0.x - 1.0;
  let sx = x - shaft + (z - GROUND) * 0.12;
  if (z < BASE + 0.1 && abs(sx) < 0.65 * u.p0.y) {
    let streak = fract(sx * 9.0 + z * 0.4);
    if (streak < 0.45) {
      return code(3);
    }
  }
  return code(sky(z, x));
}
