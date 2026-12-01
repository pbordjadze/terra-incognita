// The frosted glass of the Lumia's screen (screen.wgsl): a point of light seen through it spreads into a
// halo. One direction at a time, nine taps of a gaussian, on a smaller copy.

struct Blur {
    step: vec4f,     // the texel step to read along (uv), .z the gain
};

@group(0) @binding(0) var<uniform> bl: Blur;
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var src: texture_2d<f32>;

struct VOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VOut {
    var o: VOut;
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    o.pos = vec4f(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = vec2f(p.x, 1.0 - p.y);
    return o;
}

// The frosted glass, one direction at a time: nine taps of a gaussian.
@fragment
fn fs_main(i: VOut) -> @location(0) vec4f {
    let w = array<f32, 5>(0.2270, 0.1945, 0.1216, 0.0541, 0.0162);
    var c = textureSampleLevel(src, samp, i.uv, 0.0).rgb * w[0];
    for (var k = 1; k < 5; k++) {
        let o = bl.step.xy * f32(k) * 1.4;
        c += textureSampleLevel(src, samp, i.uv + o, 0.0).rgb * w[k];
        c += textureSampleLevel(src, samp, i.uv - o, 0.0).rgb * w[k];
    }
    return vec4f(c * bl.step.z, 1.0);
}

