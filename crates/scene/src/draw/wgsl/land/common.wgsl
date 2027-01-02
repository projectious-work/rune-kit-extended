// What all shaders of a landscape know. Distances are metres, light is linear.
struct Frame {
    // With the shift of this frame, without it, and that of the frame before.
    clip: mat4x4<f32>,
    still: mat4x4<f32>,
    before: mat4x4<f32>,
    shade: array<mat4x4<f32>, 3>,
    // The camera and its nearest distance.
    eye: vec4<f32>,
    // Each with how much shows on its side for each metre of distance.
    right: vec4<f32>,
    up: vec4<f32>,
    ahead: vec4<f32>,
    // The direction to the sun, and the number of the frame.
    sun: vec4<f32>,
    // Its light, and the exposure.
    sunlight: vec4<f32>,
    above: vec4<f32>,
    beside: vec4<f32>,
    // Seconds, wind, clouds and haze.
    air: vec4<f32>,
    // Pixels that are drawn and pixels that show.
    size: vec4<f32>,
    // The shift in clip space, whether there is no frame before, and whether beams are drawn.
    shift: vec4<f32>,
    // From where trees are pictures, until where all of them show, their height and the grass.
    trees: vec4<f32>,
    // Half of the width of each picture of shadows, and pixels along their side.
    shades: vec4<f32>,
    // Metres along a side and metres of depth of each picture of the ground, bark and stone.
    soils: array<vec4<f32>, 11>,
}
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var fine_heights: texture_2d<f32>;
@group(0) @binding(2) var far_heights: texture_2d<f32>;
@group(0) @binding(3) var fine_first: texture_2d<f32>;
@group(0) @binding(4) var fine_second: texture_2d<f32>;
@group(0) @binding(5) var far_first: texture_2d<f32>;
@group(0) @binding(6) var far_second: texture_2d<f32>;
@group(0) @binding(7) var edges: sampler;
@group(0) @binding(8) var grain: texture_2d<f32>;
@group(0) @binding(9) var again: sampler;

const LAND: f32 = 4096.0;
const FINE: f32 = 2048.0;
const COARSE: f32 = 512.0;
const COARSE_STEP: f32 = 32.0;
const PI: f32 = 3.14159265;

fn map_height(map: texture_2d<f32>, at: vec2<f32>, side: f32) -> f32 {
    let low = floor(at);
    let part = at - low;
    let most = vec2<i32>(i32(side) - 1);
    let a = clamp(vec2<i32>(low), vec2<i32>(0), most);
    let b = clamp(vec2<i32>(low) + 1, vec2<i32>(0), most);
    let top = mix(textureLoad(map, a, 0).r, textureLoad(map, vec2<i32>(b.x, a.y), 0).r, part.x);
    let bottom = mix(textureLoad(map, vec2<i32>(a.x, b.y), 0).r, textureLoad(map, b, 0).r, part.x);
    return mix(top, bottom, part.y);
}
// How much the fine map counts: 1 within the land, 0 beyond it.
fn within_land(at: vec2<f32>) -> f32 {
    let far = max(abs(at.x), abs(at.y));
    return 1.0 - smoothstep(LAND / 2.0 - 140.0, LAND / 2.0 - 12.0, far);
}
fn ground(at: vec2<f32>) -> f32 {
    let part = within_land(at);
    var high = 0.0;
    if (part > 0.0) {
        high += part * map_height(fine_heights, at / 2.0 + FINE / 2.0, FINE);
    }
    if (part < 1.0) {
        high += (1.0 - part) * map_height(far_heights, at / COARSE_STEP + COARSE / 2.0, COARSE);
    }
    return high;
}
struct Cover {
    slope: vec2<f32>,
    wood: f32,
    wet: f32,
    path: f32,
    rock: f32,
    needles: f32,
    lush: f32,
}
fn cover_at(at: vec2<f32>, level: f32) -> Cover {
    let part = within_land(at);
    let near = (at / 2.0 + FINE / 2.0 + 0.5) / FINE;
    let far = (at / COARSE_STEP + COARSE / 2.0 + 0.5) / COARSE;
    let a = mix(textureSampleLevel(far_first, edges, far, max(level - 4.0, 0.0)),
        textureSampleLevel(fine_first, edges, near, level), part);
    let b = mix(textureSampleLevel(far_second, edges, far, max(level - 4.0, 0.0)),
        textureSampleLevel(fine_second, edges, near, level), part);
    return Cover(a.xy * 2.0 - 1.0, a.z, a.w, b.x, b.y, b.z, b.w);
}
fn upright(slope: vec2<f32>) -> vec3<f32> {
    return vec3<f32>(slope.x, sqrt(max(1.0 - dot(slope, slope), 0.01)), slope.y);
}
fn chance(at: vec2<u32>, seed: u32) -> u32 {
    var n = (at.x * 0x9e3779b1u) ^ (at.y * 0x85ebca77u) ^ (seed * 0xc2b2ae3du);
    n = (n ^ (n >> 15u)) * 0x2c1b3c6du;
    n = (n ^ (n >> 12u)) * 0x297a2d39u;
    return n ^ (n >> 15u);
}
fn part_of(bits: u32) -> f32 {
    return f32(bits >> 8u) / 16777216.0;
}
// Even noise over neighbouring pixels that moves with each frame.
fn dots(pixel: vec2<f32>) -> f32 {
    // Frames that follow each other fill the gaps of those before as evenly as can be.
    let own = 52.9829189 * fract(dot(pixel, vec2<f32>(0.06711056, 0.00583715)));
    return fract(own + 0.61803399 * (frame.sun.w % 64.0));
}
fn grass_color(at: vec2<f32>, lush: f32, wood: f32) -> vec3<f32> {
    let large = textureSampleLevel(grain, again, at / 310.0, 0.0).r;
    let small = textureSampleLevel(grain, again, at / 47.0, 1.0).b;
    let dry = smoothstep(0.35, 0.9, large * 0.7 + small * 0.5 - lush * 0.25);
    let green = mix(vec3<f32>(0.036, 0.08, 0.011), vec3<f32>(0.066, 0.122, 0.019), small);
    return mix(green, vec3<f32>(0.17, 0.165, 0.055), dry * 0.22) * mix(1.0, 0.75, wood);
}
// How high grass stands, in metres.
fn grass_height(own: Cover, at: vec2<f32>) -> f32 {
    let patchy = textureSampleLevel(grain, again, at / 29.0, 1.0).b;
    let open = (1.0 - smoothstep(0.1, 0.55, own.wood)) * mix(0.45, 0.8, own.lush);
    let under = own.wood * smoothstep(0.52, 0.72, patchy) * 0.34;
    // Grass stands in tufts.
    let tuft = mix(0.55, 1.3, smoothstep(0.3, 0.75, textureSampleLevel(grain, again, at / 13.0, 0.0).b));
    let high = max(open * mix(0.65, 1.15, patchy), under) * tuft;
    let reeds = smoothstep(0.02, 0.3, own.wet) * (1.0 - smoothstep(0.6, 0.85, own.wet)) * 0.9;
    return max(high, reeds) * (1.0 - smoothstep(0.02, 0.4, own.path)) * (1.0 - smoothstep(0.25, 0.7, own.rock))
        * (1.0 - smoothstep(0.75, 0.95, own.wet));
}
// How far wind moves something at a place, for each metre of height.
fn gust(at: vec2<f32>) -> vec2<f32> {
    let time = frame.air.x;
    let wave = textureSampleLevel(grain, again, at / 130.0 - vec2<f32>(0.05, 0.021) * time, 1.0).r;
    let quick = textureSampleLevel(grain, again, at / 37.0 - vec2<f32>(0.13, 0.06) * time, 1.0).b;
    return vec2<f32>(0.9, 0.42) * (wave * 1.3 + quick * 0.5 - 0.45) * frame.air.y;
}
fn folded(way: vec3<f32>) -> vec2<f32> {
    let flat = way / (abs(way.x) + abs(way.y) + abs(way.z));
    if (flat.y >= 0.0) {
        return flat.xz * 0.5 + 0.5;
    }
    let side = select(vec2<f32>(-1.0), vec2<f32>(1.0), flat.xz >= vec2<f32>(0.0));
    return (1.0 - abs(flat.zx)) * side * 0.5 + 0.5;
}
fn unfolded(own: vec2<f32>) -> vec3<f32> {
    let at = own * 2.0 - 1.0;
    let high = 1.0 - abs(at.x) - abs(at.y);
    if (high >= 0.0) {
        return normalize(vec3<f32>(at.x, high, at.y));
    }
    let side = select(vec2<f32>(-1.0), vec2<f32>(1.0), at >= vec2<f32>(0.0));
    let back = (1.0 - abs(at.yx)) * side;
    return normalize(vec3<f32>(back.x, high, back.y));
}
// The surface of what shows at a pixel.
struct Surface {
    // Its color as a root, and how open it is to light from all sides.
    @location(0) color: vec4<f32>,
    // Its direction, how rough it is, and how much light goes through it; water has 1.
    @location(1) way: vec4<f32>,
}
fn surface(color: vec3<f32>, open: f32, way: vec3<f32>, rough: f32, through: f32) -> Surface {
    return Surface(vec4<f32>(sqrt(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0))), open),
        vec4<f32>(folded(way), rough, through));
}
struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}
// A triangle over the whole picture.
@vertex
fn everywhere(@builtin(vertex_index) index: u32) -> Corner {
    let uv = vec2<f32>(f32(index & 1u) * 2.0, f32(index >> 1u) * 2.0);
    return Corner(vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}
