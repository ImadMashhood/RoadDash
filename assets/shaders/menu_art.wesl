import bevy_render::globals::Globals;
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> foliage: vec4<f32>;
@group(1) @binding(1) var artwork: texture_2d<f32>;
@group(1) @binding(2) var artwork_sampler: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let canopy = (uv - foliage.xy) / foliage.zw;
    let region = 1.0 - smoothstep(0.35, 1.0, length(canopy));
    let edge = smoothstep(0.0, 0.022, uv.x) * smoothstep(0.0, 0.022, 1.0 - uv.x)
        * smoothstep(0.0, 0.018, uv.y) * smoothstep(0.0, 0.018, 1.0 - uv.y);
    let phase = globals.time * 1.35;
    let gust = sin(phase + uv.y * 15.0) + 0.32 * sin(phase * 1.9 + uv.x * 24.0);
    let offset = vec2<f32>(gust, 0.35 * sin(phase + uv.x * 18.0));
    return textureSample(artwork, artwork_sampler, uv + offset * (region * edge * 0.005));
}
