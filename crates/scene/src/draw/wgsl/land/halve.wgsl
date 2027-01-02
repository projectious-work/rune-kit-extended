// Makes a picture half as large.
@group(1) @binding(0) var larger: texture_2d<f32>;
@fragment
fn halved(in: Corner) -> @location(0) vec4<f32> {
    return textureSampleLevel(larger, edges, in.uv, 0.0);
}
