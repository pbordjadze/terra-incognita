// Shared by the wings' globes (pass.rs): their bindings, and the Earth's facts read the way every one
// of them needs them (tools/globe/build.py's docstring is the layout of each texture).

@group(0) @binding(0) var<uniform> U: View;
@group(1) @binding(0) var geoTex: texture_2d<f32>;
@group(1) @binding(1) var terrainTex: texture_2d<f32>;
@group(1) @binding(2) var floorTex: texture_2d<f32>;
@group(1) @binding(3) var iceTex: texture_2d_array<f32>;
@group(1) @binding(4) var landA: texture_2d<f32>;
@group(1) @binding(5) var landB: texture_2d<f32>;
@group(1) @binding(6) var linearS: sampler;

struct Hall {
    a: vec4f,   // seconds, how much shows, Reduce Motion (1 on), the drawing's number
    b: vec4f,   // the camera's longitude, latitude (degrees), zoom, unused
};
@group(2) @binding(0) var<uniform> H: Hall;

struct Facts {
    d: f32,        // the coast's signed distance (map pixels at 4096; land positive)
    fwD: f32,      // its change a screen pixel
    height: f32,   // metres: land up, sea down
    hill: f32,     // hillshade, -1..1, lit from the north-west
    river: f32,    // a river's signed distance (map pixels; 0 on the river), large far from one
    fwR: f32,
    green: f32,    // how much the month's ground is forest or field, 0..1
    dry: f32,      // how much it is desert or bare ground, 0..1
    snow: f32,     // the ice caps and the sea's pack ice, 0..1
    depth: f32,    // the sea's depth, metres (0 on land)
};

// (every derivative is taken here, before any branch)
fn facts(G: Ground) -> Facts {
    var f: Facts;
    let gr = uv_grad(G.uv);
    let g = textureSampleGrad(geoTex, linearS, G.uv, gr.dx, gr.dy);
    let t = textureSampleGrad(terrainTex, linearS, G.uv, gr.dx, gr.dy);
    let fine = (g.r * 255.0 - 128.0) / 8.0;
    let coarse = (g.g * 255.0 - 128.0) * 2.0;
    f.d = select(fine, coarse, abs(coarse) > 14.0);
    f.fwD = max(fwidth(f.d), 1e-5);
    f.hill = (t.r * 255.0 - 128.0) / 127.0;
    let h = t.g * 255.0 - 128.0;
    f.height = select(h * 87.0, h * 50.0, h >= 0.0);
    f.depth = max(-f.height, 0.0);
    f.river = (t.b * 255.0 - 128.0) / 16.0;
    f.fwR = max(fwidth(f.river), 1e-5);
    let broad = mix(textureSampleLevel(landA, linearS, G.uv, 5.0).rgb, textureSampleLevel(landB, linearS, G.uv, 5.0).rgb, U.time.w);
    f.green = clamp((broad.g - 0.5 * (broad.r + broad.b)) * 9.0, 0.0, 1.0);
    f.dry = clamp((broad.r - broad.b) * 7.0 - 0.4, 0.0, 1.0) * (1.0 - f.green);
    let lightness = dot(broad, vec3f(0.33));
    let capped = smoothstep(0.86, 0.93, lightness) * smoothstep(-0.06, 0.0, broad.b - broad.r);
    let pack = mix(textureSampleLevel(iceTex, linearS, G.uv, i32(U.time.y), 0.0).r,
                   textureSampleLevel(iceTex, linearS, G.uv, i32(U.time.z), 0.0).r, U.time.w);
    f.snow = max(max(capped, smoothstep(0.35, 0.6, pack)), smoothstep(-1.10, -1.18, G.lat));
    return f;
}

// a direction in the globe's world, in the view's space (x right, y up, z toward the reader)
fn to_view(w: vec3f) -> vec3f { return vec3f(dot(U.rot0.xyz, w), dot(U.rot1.xyz, w), dot(U.rot2.xyz, w)); }

// east and north on the Earth at a ground point, in the view's space
fn east_v(G: Ground) -> vec3f { return to_view(vec3f(cos(G.lon), 0.0, -sin(G.lon))); }
fn north_v(G: Ground) -> vec3f { return to_view(vec3f(-sin(G.lat) * sin(G.lon), cos(G.lat), -sin(G.lat) * cos(G.lon))); }

// how much of a pixel the Earth's disc covers (its rim antialiased), and the rim's distance in pixels
fn disc_cover(G: Ground) -> f32 {
    let R = U.disc.z * U.frame.z;
    let px = (sqrt(G.r2) - 1.0) * R;
    return 1.0 - smoothstep(-0.5, 0.5, px);
}
fn rim_px(G: Ground) -> f32 { return (sqrt(G.r2) - 1.0) * U.disc.z * U.frame.z; }

// a painter's swatch, as written (the target is not sRGB-converted: the passes work in display values, as
// the kit's ground does)
fn hex(h: u32) -> vec3f {
    return vec3f(f32((h >> 16u) & 255u), f32((h >> 8u) & 255u), f32(h & 255u)) / 255.0;
}
