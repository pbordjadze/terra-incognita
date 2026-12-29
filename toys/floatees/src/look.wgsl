// Floatees' picture, as the Genesis Demo's elements were composited: the stars, then the planet (its own
// render, lit by a key light and by a strong local light over each of the people's toys, as Tom Duff lit the
// planet under the ring of fire), then the particles, each a point light source whose colour is added, never
// matted, into the frame buffer and clamped there, motion-blurred as an antialiased line from where it was as
// the shutter opened to where it is, brightest at its head.

struct U {
    eye: vec4<f32>,     // xyz the eye (globe radii), w the focal length (px)
    right: vec4<f32>,   // xyz, w the screen's centre x (px)
    up: vec4<f32>,      // xyz, w the screen's centre y (px)
    fwd: vec4<f32>,     // xyz, w the time (s)
    screen: vec4<f32>,  // width, height (px), px a point, how many lights
    key: vec4<f32>,     // the key light's direction, w the planet's brightness
    lights: array<vec4<f32>, 16>,  // xyz a place on the globe, w strength
    tints: array<vec4<f32>, 16>,   // rgb its colour
};

@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var sea_tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

const PI: f32 = 3.14159265;

struct Full {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> Full {
    let x = f32((i << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(i & 2u) * 2.0 - 1.0;
    var o: Full;
    o.pos = vec4<f32>(x, y, 0.0, 1.0);
    return o;
}

fn hash2(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(443.897, 441.423));
    let r = q + dot(q, q.yx + 19.19);
    return fract((r.x + r.y) * r.x);
}

fn ray(px: vec2<f32>) -> vec3<f32> {
    let f = u.eye.w;
    let d = u.fwd.xyz + (px.x - u.right.w) / f * u.right.xyz - (px.y - u.up.w) / f * u.up.xyz;
    return normalize(d);
}

// the stars element: fixed points of light, a few bright, most faint
fn stars(px: vec2<f32>) -> vec3<f32> {
    let cell = floor(px / (3.0 * u.screen.z));
    let h = hash2(cell);
    if (h < 0.986) {
        return vec3<f32>(0.0);
    }
    let c = (cell + vec2<f32>(hash2(cell + 7.1), hash2(cell + 3.3)) * 0.6 + 0.2) * 3.0 * u.screen.z;
    let d = length(px - c) / u.screen.z;
    let b = pow((h - 0.986) / 0.014, 3.0) * 0.8 + 0.06;
    return vec3<f32>(0.8, 0.85, 1.0) * b * clamp(1.2 - d, 0.0, 1.0);
}

fn sea_colour(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    let lon = atan2(p.y, p.x);
    let lat = asin(clamp(p.z, -1.0, 1.0));
    let uv = vec2<f32>(lon / (2.0 * PI) + 0.5, 0.5 - lat / PI);
    let s = textureSampleLevel(sea_tex, samp, uv, 0.0);
    let coast = (s.r * 255.0 - 128.0) / 4.0;           // texels, land positive
    let px_per_texel = u.eye.w * 0.003 / max(length(u.eye.xyz - p), 0.1);
    let land = smoothstep(-0.5, 0.5, coast * px_per_texel);
    let depth = max((127.0 - s.g * 255.0) * 87.0, 0.0);  // metres
    let height = max((s.g * 255.0 - 128.0) * 50.0, 0.0);
    let shade = (s.b * 255.0 - 128.0) / 128.0;
    let shelf = exp(-depth / 900.0);
    let ocean = mix(vec3<f32>(0.014, 0.034, 0.085), vec3<f32>(0.035, 0.105, 0.160), shelf);
    let green = mix(vec3<f32>(0.075, 0.085, 0.050), vec3<f32>(0.120, 0.095, 0.070), clamp(height / 1500.0, 0.0, 1.0));
    let snow = smoothstep(62.0, 72.0, abs(lat * 180.0 / PI)) * 0.5 + smoothstep(2500.0, 4500.0, height) * 0.4;
    let ground = mix(green * (1.0 + 0.5 * shade), vec3<f32>(0.32, 0.33, 0.36), clamp(snow, 0.0, 1.0));
    let lit = max(dot(n, u.key.xyz), 0.0);
    let half_v = normalize(u.key.xyz + v);
    let glint = pow(max(dot(n, half_v), 0.0), 40.0) * 0.06 * (1.0 - land);
    var c = mix(ocean, ground, land) * (0.30 + 0.85 * lit) + vec3<f32>(0.5, 0.55, 0.6) * glint * lit;
    // the strong local lights over the people's toys
    let nl = i32(u.screen.w);
    for (var i = 0; i < 16; i = i + 1) {
        if (i >= nl) {
            break;
        }
        let l = u.lights[i];
        let d = length(p - l.xyz);
        let reach = 0.05;
        c = c + u.tints[i].rgb * l.w * (0.35 / (1.0 + (d / reach) * (d / reach) * 8.0));
    }
    return c * u.key.w;
}

@fragment
fn fs_main(in: Full) -> @location(0) vec4<f32> {
    let px = in.pos.xy;
    let d = ray(px);
    let e = u.eye.xyz;
    let b = dot(e, d);
    let disc = b * b - (dot(e, e) - 1.0);
    // the sky: the stars, and the atmosphere's thin rim round the limb
    let miss = sqrt(max(dot(e, e) - b * b, 0.0));   // the ray's nearest pass to the centre (radii)
    let rim = exp(-max(miss - 1.0, 0.0) * 70.0) * 0.22;
    if (disc < 0.0) {
        return vec4<f32>(stars(px) + vec3<f32>(0.10, 0.20, 0.42) * rim, 1.0);
    }
    let t = -b - sqrt(disc);
    let p = e + d * t;
    let n = normalize(p);
    let c = sea_colour(p, n, -d);
    let edge = 1.0 - clamp(dot(n, -d), 0.0, 1.0);
    return vec4<f32>(c + vec3<f32>(0.08, 0.16, 0.34) * pow(edge, 3.0) * 0.5, 1.0);
}

// ---- the particles ----

struct Inst {
    @location(0) a: vec4<f32>,   // xyz where it was as the shutter opened (its tail), w its size (points)
    @location(1) b: vec4<f32>,   // xyz where it is now (its head); w 0: a and b are (lon, lat) on the surface
    @location(2) c: vec4<f32>,   // rgb its light
};

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) c: vec3<f32>,
    @location(1) sa: vec2<f32>,
    @location(2) sb: vec2<f32>,
    @location(3) r: f32,
};

fn project(p: vec3<f32>) -> vec3<f32> {
    let v = p - u.eye.xyz;
    let z = dot(v, u.fwd.xyz);
    let f = u.eye.w / max(z, 1e-3);
    return vec3<f32>(u.right.w + dot(v, u.right.xyz) * f, u.up.w - dot(v, u.up.xyz) * f, z);
}

fn sphere(lonlat: vec2<f32>) -> vec3<f32> {
    let l = radians(lonlat.x);
    let a = radians(lonlat.y);
    return vec3<f32>(cos(a) * cos(l), cos(a) * sin(l), sin(a));
}

@vertex
fn vs_part(@builtin(vertex_index) vi: u32, inst: Inst) -> Out {
    var o: Out;
    var a3 = inst.a.xyz;
    var b3 = inst.b.xyz;
    if (inst.b.w < 0.5) {
        a3 = sphere(inst.a.xy);
        b3 = sphere(inst.b.xy);
    }
    let pa = project(a3);
    let pb = project(b3);
    // seen only from the near side of the planet: a particle past the limb is behind it
    let n = normalize(a3);
    let toward = normalize(u.eye.xyz - a3);
    let facing = dot(n, toward);
    let above = length(a3) - 1.0;
    // (a spark high enough clears the limb: the planet hides it only below the line of sight)
    let q = dot(a3, -toward);
    let hid = facing < 0.0 && (dot(a3, a3) - q * q) < 1.0;
    var fade = smoothstep(-0.02, 0.12, facing);
    if (above > 0.0005) {
        fade = select(1.0, 0.0, hid);
    }
    let r = max(inst.a.w * u.screen.z * 0.5, 0.35);
    let w = r + 1.5;
    var dir = pb.xy - pa.xy;
    let len = length(dir);
    if (len > 1e-4) {
        dir = dir / len;
    } else {
        dir = vec2<f32>(1.0, 0.0);
    }
    let side = vec2<f32>(-dir.y, dir.x);
    let corner = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0));
    let k = corner[vi];
    let base = select(pa.xy, pb.xy, k.x > 0.0);
    let at = base + dir * k.x * w + side * k.y * w;
    o.pos = vec4<f32>(at.x / u.screen.x * 2.0 - 1.0, 1.0 - at.y / u.screen.y * 2.0, 0.0, 1.0);
    if (fade <= 0.0 || pa.z < 0.0) {
        o.pos = vec4<f32>(-9.0, -9.0, 0.0, 1.0);
    }
    o.c = inst.c.rgb * fade;
    o.sa = pa.xy;
    o.sb = pb.xy;
    o.r = r;
    return o;
}

@fragment
fn fs_part(in: Out) -> @location(0) vec4<f32> {
    let p = in.pos.xy;
    let ab = in.sb - in.sa;
    let h = clamp(dot(p - in.sa, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    let d = length(p - in.sa - ab * h);
    // antialiased: full inside the radius, falling to nothing over a pixel and a half beyond
    let cov = clamp((in.r + 0.75 - d) / 1.5, 0.0, 1.0);
    let core = exp(-d * d / max(in.r * in.r, 0.25)) * 0.6;
    // a streak is brightest at its head, where the particle is now, and dies away to its tail
    let tail = mix(1.0, mix(0.25, 1.0, h), smoothstep(1.0, 4.0, length(ab)));
    return vec4<f32>(in.c * (cov * 0.7 + core) * tail, 0.0);
}
