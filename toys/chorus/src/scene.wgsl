// One exposure of the Earth as the camera of 1908 had it in front of it: the globe by day in its own colours,
// the dawn's warm light along the terminator, the lights of the cities by night, black space round it. The
// toy's painter draws the birds over it; the print (print.wgsl) reads it through one of the two filters.

struct S {
    disc: vec4f,   // centre x, y and radius (record pixels), unused
    e: vec4f,      // screen right on the Earth
    n: vec4f,      // screen up
    f: vec4f,      // toward the eye
    sun: vec4f,    // the sun's direction; w the seconds
};

@group(0) @binding(0) var<uniform> s: S;
@group(0) @binding(1) var earth: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

const PI: f32 = 3.14159265;

@vertex fn vs_main(@builtin(vertex_index) id: u32) -> @builtin(position) vec4f {
    let p = vec2f(select(-1.0, 3.0, id == 1u), select(-1.0, 3.0, id == 2u));
    return vec4f(p, 0.0, 1.0);
}

fn hash2(p: vec2f) -> f32 {
    var p3 = fract(vec3f(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

@fragment fn fs_main(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let x = (pos.x - s.disc.x) / s.disc.z;
    let y = (s.disc.y - pos.y) / s.disc.z;
    let d2 = x * x + y * y;
    let sun = s.sun.xyz;
    // the air: a thin bright rim where the day side meets space, warm at the dawn's edge
    let rim = sqrt(max(d2, 0.0));
    if (d2 > 1.0) {
        let out = rim - 1.0;
        let dir = normalize(s.e.xyz * x + s.n.xyz * y);
        let lit = smoothstep(-0.25, 0.3, dot(dir, sun));
        let glow = exp(-out * s.disc.z / 5.0) * lit;
        let warm = 1.0 - smoothstep(0.0, 0.5, dot(dir, sun));
        // a few faint stars, fixed on the sky
        let st = hash2(floor(pos.xy / 2.0) + vec2f(17.0, 3.0));
        let star = select(0.0, (st - 0.9994) * 900.0, st > 0.9994);
        let air = mix(vec3f(0.42, 0.55, 0.62), vec3f(0.85, 0.5, 0.3), warm) * glow * 0.55;
        return vec4f(air + vec3f(star * 0.22), 1.0);
    }
    let z = sqrt(1.0 - d2);
    let g = normalize(s.e.xyz * x + s.n.xyz * y + s.f.xyz * z);
    let lat = asin(clamp(g.z, -1.0, 1.0));
    let lon = atan2(g.y, g.x);
    let uv = vec2f(lon / (2.0 * PI) + 0.5, 0.5 - lat / PI);
    let tex = textureSampleLevel(earth, samp, uv, 0.0);
    let mu = dot(g, sun); // the sine of the sun's height there
    // full day light once the sun is up, falling through the civil twilight (to 6 degrees under: -0.105)
    let up = smoothstep(-0.02, 0.05, mu);
    let day = up * (0.22 + 0.78 * sqrt(clamp(mu, 0.0, 1.0)));
    let dawn = smoothstep(-0.11, 0.0, mu) * (1.0 - smoothstep(0.0, 0.2, mu));
    // the twilight before the sun: the sky's light on the ground, growing through the civil twilight
    let twi = smoothstep(-0.12, 0.0, mu) * (1.0 - up);
    var col = tex.rgb * (0.035 + 0.9 * day + 0.16 * twi * vec3f(1.2, 0.85, 0.75));
    // low sun: its light warm, long and gold on the ground
    let low = 1.0 - smoothstep(0.02, 0.3, mu);
    col = mix(col, col * vec3f(1.4, 0.9, 0.55), low * up);
    // the twilight's own glow over the land and sea just before sunrise
    col += vec3f(0.62, 0.34, 0.2) * dawn * 0.035;
    // the cities' lights by night, out as the light comes
    let night = 1.0 - smoothstep(-0.12, -0.02, mu);
    // (faint: a camera of 1908 would hardly have caught them, and they must never be taken for the birds)
    let lamps = pow(tex.a, 1.8) * night;
    col += vec3f(1.0, 0.78, 0.45) * lamps * 0.3;
    // the limb darker, the air thickening there on the day side
    col *= 0.72 + 0.28 * z;
    col += vec3f(0.35, 0.42, 0.48) * pow(1.0 - z, 4.0) * day * 0.35;
    // the disc's edge softened a pixel
    let edge = clamp((1.0 - rim) * s.disc.z, 0.0, 1.0);
    return vec4f(col * edge, 1.0);
}
