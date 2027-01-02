@group(1) @binding(0) var flora_color: texture_2d_array<f32>;
@group(1) @binding(1) var flora_surface: texture_2d_array<f32>;
@group(1) @binding(2) var soil_color: texture_2d_array<f32>;
@group(1) @binding(3) var soil_surface: texture_2d_array<f32>;
@group(1) @binding(4) var tree_color: texture_2d_array<f32>;
@group(1) @binding(5) var tree_surface: texture_2d_array<f32>;

struct Soil {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec3<f32>,
    // How far the tops of trees are above the ground here.
    @location(1) tops: f32,
}

// How high the closed tops of trees stand where trees are far away.
fn far_tops(at: vec2<f32>, wood: f32, far: f32) -> f32 {
    let origin = frame.trees.y;
    return frame.trees.z * smoothstep(0.25, 0.85, wood) * smoothstep(origin * 0.45, origin * 1.3, far);
}

@vertex
fn soil_corner(@builtin(vertex_index) index: u32, @location(0) tile: vec4<f32>) -> Soil {
    // 33 by 33 corners.
    var cell = vec2<f32>(f32(index % 33u), f32(index / 33u));
    var at = tile.xy + cell / 32.0 * tile.z;
    let high = ground(at);
    let far = distance(vec3<f32>(at.x, high, at.y), frame.eye.xyz);
    // Every second corner moves to its neighbour before a coarser tile takes over.
    let blend = clamp((far / tile.w - 0.72) / 0.24, 0.0, 1.0);
    cell -= fract(cell / 2.0) * 2.0 * blend;
    at = tile.xy + cell / 32.0 * tile.z;
    var out: Soil;
    let own = cover_at(at, clamp(log2(max(far, 1.0) / 150.0), 0.0, 6.0));
    out.tops = far_tops(at, own.wood, far);
    out.at = vec3<f32>(at.x, ground(at) + out.tops, at.y);
    out.position = frame.clip * vec4<f32>(out.at, 1.0);
    return out;
}

struct Layered {
    color: vec3<f32>,
    high: f32,
    way: vec2<f32>,
    open: f32,
}
// One picture of soil, twice in different sizes and turns, so that nobody sees it repeat.
fn layered(layer: i32, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, size: f32, pick: f32) -> Layered {
    let turn = mat2x2<f32>(0.829, 0.559, -0.559, 0.829);
    let a = 1.0 / size;
    let b = 0.617 / size;
    let c0 = textureSampleGrad(soil_color, again, at * a, layer, dx * a, dy * a);
    let s0 = textureSampleGrad(soil_surface, again, at * a, layer, dx * a, dy * a);
    let c1 = textureSampleGrad(soil_color, again, turn * at * b, layer, turn * dx * b, turn * dy * b);
    let s1 = textureSampleGrad(soil_surface, again, turn * at * b, layer, turn * dx * b, turn * dy * b);
    let way1 = (s1.xy * 2.0 - 1.0) * turn;
    return Layered(mix(c0.rgb, c1.rgb, pick), mix(c0.a, c1.a, pick),
        mix(s0.xy * 2.0 - 1.0, way1, pick), mix(s0.w, s1.w, pick));
}

@fragment
fn soil_color_at(in: Soil) -> Surface {
    let at = in.at.xz;
    let far = distance(in.at, frame.eye.xyz);
    let dx = dpdx(at);
    let dy = dpdy(at);
    let own = cover_at(at, clamp(log2(max(length(dx), length(dy)) / 2.0), 0.0, 8.0));
    var way = upright(own.slope);
    let large = textureSampleGrad(grain, again, at / 71.0, dx / 71.0, dy / 71.0);
    let small = textureSampleGrad(grain, again, at / 7.3, dx / 7.3, dy / 7.3);
    let pick = smoothstep(0.35, 0.65, large.b);
    let jagged = (small.b - 0.5) * 0.7 + (large.b - 0.5) * 0.5;
    let rock = smoothstep(0.3, 0.6, own.rock + jagged * 0.6);
    let path = smoothstep(0.35, 0.6, own.path + jagged * 0.45);
    let shore = smoothstep(0.25, 0.55, own.wet + jagged * 0.4);
    let wood = smoothstep(0.18, 0.5, own.wood + jagged * 0.5);
    var parts = vec4<f32>(wood, 1.0 - wood, 0.0, 0.0);
    parts = mix(parts, vec4<f32>(0.0, 0.0, 1.0, 0.0), max(path, shore));
    parts = mix(parts, vec4<f32>(0.0, 0.0, 0.0, 1.0), rock);
    let sizes = array<f32, 4>(1.9, 1.5, 2.3, 7.0);
    var color = vec3<f32>(0.0);
    var bend = vec2<f32>(0.0);
    var open = 0.0;
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        if (parts[i] > 0.01) {
            let one = layered(i, at, dx, dy, sizes[i], pick);
            // What stands higher shows first where two kinds meet.
            let weight = pow(parts[i], 1.5) * (0.12 + one.high);
            color += one.color * weight;
            bend += one.way * weight;
            open += one.open * weight;
            sum += weight;
        }
    }
    color /= sum;
    bend /= sum;
    open /= sum;
    let near = 1.0 - smoothstep(25.0, 160.0, far);
    way = normalize(way + vec3<f32>(bend.x, 0.0, bend.y) * (0.35 + 0.65 * near));
    color *= mix(0.72, 1.28, large.r);
    // From far away grass is a color of the ground.
    let blades = grass_height(own, at) * 1.3;
    let field = grass_color(at, own.lush, own.wood) * mix(0.72, 1.15, small.b);
    let turf = parts.y * clamp(blades * 1.6, 0.0, 1.0);
    color = mix(color, field, turf * mix(0.5, 1.0, smoothstep(8.0, 70.0, far)));
    var rough = 0.92;
    // Wet earth is darker and smoother.
    let wet = smoothstep(0.45, 1.0, own.wet);
    color *= mix(1.0, 0.45, wet);
    rough = mix(rough, 0.45, wet * (1.0 - wood));
    // Under the tops of far trees nothing of the ground shows.
    let tops = smoothstep(0.5, 5.0, in.tops);
    if (tops > 0.0) {
        let crown = textureSampleGrad(grain, again, at / 76.0, dx / 76.0, dy / 76.0);
        let high = crown.g;
        let beside = vec2<f32>(
            textureSampleGrad(grain, again, (at + vec2<f32>(0.9, 0.0)) / 76.0, dx / 76.0, dy / 76.0).g,
            textureSampleGrad(grain, again, (at + vec2<f32>(0.0, 0.9)) / 76.0, dx / 76.0, dy / 76.0).g);
        let steep = (vec2<f32>(high) - beside) * 7.0 * (1.0 - smoothstep(900.0, 3500.0, far) * 0.6);
        let round = normalize(way + vec3<f32>(steep.x, 0.0, steep.y));
        let dark = vec3<f32>(0.026, 0.038, 0.018);
        let light = vec3<f32>(0.055, 0.076, 0.028);
        let kind = clamp(own.needles + (crown.b - 0.5) * 0.9, 0.0, 1.0);
        let leaves = mix(light, dark, kind) * mix(0.55, 1.2, high) * mix(0.8, 1.2, large.r);
        color = mix(color, leaves, tops);
        way = normalize(mix(way, round, tops));
        open = mix(open, mix(0.3, 1.0, smoothstep(0.2, 0.95, high)), tops);
        return surface(color, open, way, 0.9, tops * 0.3);
    }
    return surface(color, open, way, rough, 0.0);
}

// Water is one flat surface; where the ground is higher it does not show.
struct Water {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
}
@vertex
fn water_corner(@builtin(vertex_index) index: u32) -> Water {
    let side = array<vec2<f32>, 6>(vec2<f32>(-1.0, -1.0), vec2<f32>(-1.0, 1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(1.0, -1.0));
    let at = side[index] * LAND * 0.75;
    return Water(frame.clip * vec4<f32>(at.x, 0.0, at.y, 1.0), at);
}
@fragment
fn water_color(in: Water) -> Surface {
    let deep = -ground(in.at);
    if (deep < 0.0) {
        discard;
    }
    // Light gets lost on its way down and up.
    let bed = vec3<f32>(0.12, 0.1, 0.06);
    let clear = exp(-deep * vec3<f32>(1.5, 0.8, 1.1));
    let color = mix(vec3<f32>(0.006, 0.014, 0.01), bed, clear);
    return surface(color, smoothstep(0.0, 0.25, deep), vec3<f32>(0.0, 1.0, 0.0), 0.05, 1.0);
}
