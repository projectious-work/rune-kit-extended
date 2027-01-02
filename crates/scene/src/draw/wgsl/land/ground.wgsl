@group(1) @binding(0) var flora_color: texture_2d_array<f32>;
@group(1) @binding(1) var flora_surface: texture_2d_array<f32>;
@group(1) @binding(2) var soil_color: texture_2d_array<f32>;
@group(1) @binding(3) var soil_way: texture_2d_array<f32>;
@group(1) @binding(4) var tree_color: texture_2d_array<f32>;
@group(1) @binding(5) var tree_surface: texture_2d_array<f32>;
@group(1) @binding(6) var soil_high: texture_2d_array<f32>;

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
    rough: f32,
}
// The second picture of each pair is turned by this.
const TURN: mat2x2<f32> = mat2x2<f32>(0.829, 0.559, -0.559, 0.829);
// One picture of soil, twice in different sizes and turns, so that nobody sees it repeat.
fn layered(layer: i32, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, pick: f32) -> Layered {
    let a = 1.0 / frame.soils[layer].x;
    let b = a * 0.877;
    let c0 = textureSampleGrad(soil_color, again, at * a, layer, dx * a, dy * a);
    let s0 = textureSampleGrad(soil_way, again, at * a, layer, dx * a, dy * a).xy * 2.0 - 1.0;
    let h0 = textureSampleGrad(soil_high, again, at * a, layer, dx * a, dy * a);
    let c1 = textureSampleGrad(soil_color, again, TURN * at * b, layer, TURN * dx * b, TURN * dy * b);
    let s1 = textureSampleGrad(soil_way, again, TURN * at * b, layer, TURN * dx * b, TURN * dy * b).xy * 2.0 - 1.0;
    let h1 = textureSampleGrad(soil_high, again, TURN * at * b, layer, TURN * dx * b, TURN * dy * b);
    // Where both meet, the higher one shows.
    let share = smoothstep(0.35, 0.65, pick + (h1.x - h0.x) * 0.9 * (1.0 - abs(pick * 2.0 - 1.0)));
    let high = mix(h0, h1, share);
    return Layered(mix(c0.rgb, c1.rgb, share), high.x, mix(s0, s1 * TURN, share), mix(c0.a, c1.a, share), high.y);
}

// What lies at a place, and how much.
struct Parts {
    share: array<f32, 6>,
    pick: f32,
    own: Cover,
    wood: f32,
    large: vec4<f32>,
    small: vec4<f32>,
}
fn parts_at(at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> Parts {
    let own = cover_at(at, clamp(log2(max(length(dx), length(dy)) / 2.0), 0.0, 8.0));
    let large = textureSampleGrad(grain, again, at / 71.0, dx / 71.0, dy / 71.0);
    let small = textureSampleGrad(grain, again, at / 7.3, dx / 7.3, dy / 7.3);
    let jagged = (small.b - 0.5) * 0.7 + (large.b - 0.5) * 0.5;
    let rock = smoothstep(0.3, 0.6, own.rock + jagged * 0.6);
    let path = smoothstep(0.35, 0.6, own.path + jagged * 0.45);
    let shore = smoothstep(0.25, 0.55, own.wet + jagged * 0.4) * (1.0 - path);
    let wood = smoothstep(0.18, 0.5, own.wood + jagged * 0.5);
    let needles = smoothstep(0.35, 0.65, own.needles + jagged * 0.5);
    let free = (1.0 - rock) * (1.0 - max(path, shore));
    let share = array<f32, 6>(wood * needles * free, wood * (1.0 - needles) * free, (1.0 - wood) * free,
        path * (1.0 - rock), rock, shore * (1.0 - rock));
    return Parts(share, smoothstep(0.3, 0.7, large.b), own, wood, large, small);
}

fn soil_look(in: Soil, at: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, parts: Parts) -> Surface {
    let far = distance(in.at, frame.eye.xyz);
    let own = parts.own;
    let large = parts.large;
    let small = parts.small;
    let wood = parts.wood;
    var way = upright(own.slope);
    var color = vec3<f32>(0.0);
    var bend = vec2<f32>(0.0);
    var open = 0.0;
    var rough = 0.0;
    var sum = 0.0;
    for (var i = 0; i < 6; i++) {
        let share = parts.share[i];
        if (share > 0.01) {
            let one = layered(i, at, dx, dy, parts.pick);
            // What stands higher shows first where two kinds meet.
            let weight = pow(share, 1.5) * (0.08 + one.high * one.high);
            color += one.color * weight;
            bend += one.way * weight;
            open += one.open * weight;
            rough += one.rough * weight;
            sum += weight;
        }
    }
    color /= sum;
    bend /= sum;
    open /= sum;
    rough /= sum;
    let near = 1.0 - smoothstep(25.0, 160.0, far);
    way = normalize(way + vec3<f32>(bend.x, 0.0, bend.y) * (0.35 + 0.65 * near));
    color *= mix(0.8, 1.2, large.r);
    // From far away grass is a color of the ground.
    let blades = grass_height(own, at) * 1.3;
    let field = grass_color(at, own.lush, own.wood) * mix(0.72, 1.15, small.b);
    let turf = parts.share[2] * clamp(blades * 1.6, 0.0, 1.0);
    // Tufts and flowers still show as dots where no blades are drawn.
    let tufts = textureSampleGrad(grain, again, at / 19.0, dx / 19.0, dy / 19.0).b;
    let dotted = textureSampleGrad(grain, again, at / 31.0, dx / 31.0, dy / 31.0).a;
    let group = smoothstep(0.45, 0.7, large.b) * (1.0 - own.wood);
    var meadow = field * mix(0.45, 1.35, smoothstep(0.3, 0.7, tufts));
    meadow = mix(meadow, vec3<f32>(0.5, 0.34, 0.03), smoothstep(0.8, 1.0, dotted) * group * 0.4);
    color = mix(color, meadow, turf * mix(0.5, 1.0, smoothstep(8.0, 70.0, far)));
    // Little light gets between the blades.
    open *= 1.0 - 0.75 * turf * (1.0 - smoothstep(20.0, 80.0, far));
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

@fragment
fn soil_color_at(in: Soil) -> Surface {
    let at = in.at.xz;
    let dx = dpdx(at);
    let dy = dpdy(at);
    return soil_look(in, at, dx, dy, parts_at(at, dx, dy));
}

struct Deep {
    @location(0) color: vec4<f32>,
    @location(1) way: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}
// Near the eye the view goes on into the pictures until it meets what stands there.
@fragment
fn soil_deep_at(in: Soil) -> Deep {
    let at = in.at.xz;
    let dx = dpdx(at);
    let dy = dpdy(at);
    let parts = parts_at(at, dx, dy);
    let to_eye = frame.eye.xyz - in.at;
    let far = length(to_eye);
    let eye = to_eye / far;
    // The kind that shows most leads, and where two meet the ground is flat.
    var layer = 0;
    var most = 0.0;
    for (var i = 0; i < 6; i++) {
        if (parts.share[i] > most) {
            most = parts.share[i];
            layer = i;
        }
    }
    let fade = 1.0 - smoothstep(9.0, 16.0, far);
    let depth = frame.soils[layer].y * smoothstep(0.5, 0.85, most) * fade * abs(parts.pick * 2.0 - 1.0);
    var shift = vec2<f32>(0.0);
    var down = 0.0;
    let steep = upright(parts.own.slope);
    if (depth > 0.001 && in.tops < 0.1) {
        let turned = parts.pick > 0.5;
        let scale = select(1.0, 0.877, turned) / frame.soils[layer].x;
        // How fast the view sinks below the surface for each metre.
        let sinks = max(dot(eye, steep), 0.12);
        let steps = mix(24.0, 9.0, sinks);
        let way = eye.xz / sinks * depth;
        let dot = dots(in.position.xy);
        var high = 1.0;
        var before = vec2<f32>(0.0, 1.0);
        for (var i = 0.0; i < steps; i += 1.0) {
            let t = (i + dot) / steps;
            let place = at - way * t;
            let uv = select(place, TURN * place, turned) * scale;
            let du = select(dx, TURN * dx, turned) * scale;
            let dv = select(dy, TURN * dy, turned) * scale;
            high = textureSampleGrad(soil_high, again, uv, layer, du, dv).x;
            if (1.0 - t <= high) {
                // Between the last two steps.
                let over = high - (1.0 - t);
                let under = before.y;
                down = mix(t, before.x, clamp(over / max(over + under, 1e-4), 0.0, 1.0));
                break;
            }
            before = vec2<f32>(t, (1.0 - t) - high);
            down = t;
        }
        shift = -way * down;
    }
    let own = soil_look(in, at + shift, dx, dy, parts);
    let place = in.at - eye * down * depth / max(dot(eye, steep), 0.12);
    let clip = frame.clip * vec4<f32>(place, 1.0);
    return Deep(own.color, own.way, clip.z / clip.w);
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
