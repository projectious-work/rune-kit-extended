@group(1) @binding(0) var flora_color: texture_2d_array<f32>;
@group(1) @binding(1) var flora_surface: texture_2d_array<f32>;
@group(1) @binding(2) var soil_color: texture_2d_array<f32>;
@group(1) @binding(3) var soil_way: texture_2d_array<f32>;
@group(1) @binding(4) var tree_color: texture_2d_array<f32>;
@group(1) @binding(5) var tree_surface: texture_2d_array<f32>;
@group(1) @binding(6) var soil_high: texture_2d_array<f32>;

// What belongs to one drawing: where it fades in and out, which matrix it is for, and the sizes of
// the trees: height and width, two in each.
struct Kind {
    fade: vec4<f32>,
    // The height of the model, which picture of shadows, whether all trees have to show.
    own: vec4<f32>,
    trees: array<vec4<f32>, 4>,
}
@group(2) @binding(0) var<uniform> kind: Kind;

struct Plant {
    foot: vec3<f32>,
    size: f32,
    turn: f32,
    rank: f32,
    model: u32,
    far: f32,
}
fn plant(at: vec2<u32>, look: vec4<u32>) -> Plant {
    var own: Plant;
    let place = vec2<f32>(at) / 16.0 - LAND / 2.0;
    own.foot = vec3<f32>(place.x, ground(place), place.y);
    own.turn = f32(look.x) / 256.0 * 2.0 * PI;
    own.size = f32(look.y) / 128.0;
    own.rank = f32(look.z) / 256.0;
    own.model = look.w;
    own.far = distance(own.foot, frame.eye.xyz);
    return own;
}
fn clip_of(place: vec3<f32>) -> vec4<f32> {
    let which = i32(kind.own.y);
    if (which < 0) {
        return frame.clip * vec4<f32>(place, 1.0);
    }
    return frame.shade[which] * vec4<f32>(place, 1.0);
}
// Each tree has a shade of its own color.
fn tint(at: vec2<u32>) -> vec3<f32> {
    let bits = chance(at, 9u);
    let warm = part_of(bits) - 0.5;
    let light = part_of(bits * 77u);
    return vec3<f32>(0.7 + warm * 0.2, 0.74 + warm * 0.06, 0.58 - warm * 0.12) * mix(0.78, 1.18, light);
}

struct Leaf {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec3<f32>,
    @location(1) way: vec4<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec3<f32>,
    @location(4) @interpolate(flat) layer: i32,
    // How much light goes through it, and how much of it shows.
    @location(5) look: vec2<f32>,
}

@vertex
fn plant_corner(
    @location(0) at: vec3<f32>,
    @location(1) way: vec4<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) look: vec4<f32>,
    @location(4) place: vec2<u32>,
    @location(5) own: vec4<u32>,
) -> Leaf {
    let plant = plant(place, own);
    var out: Leaf;
    let turn = vec2<f32>(sin(plant.turn), cos(plant.turn));
    let around = mat2x2<f32>(turn.y, -turn.x, turn.x, turn.y);
    var local = at * plant.size;
    let flat = around * local.xz;
    local = vec3<f32>(flat.x, local.y, flat.y);
    // The whole plant leans with a gust, branches sway and leaves shake.
    let high = kind.own.x * plant.size;
    let gusts = gust(plant.foot.xz + local.xz * 0.5);
    let bend = pow(clamp(local.y / max(high, 0.5), 0.0, 1.0), 1.7) * min(high, 24.0) * 0.022;
    let time = frame.air.x;
    let phase = look.z * 6.283 + plant.turn;
    let shake = vec3<f32>(sin(time * 2.1 + phase), sin(time * 3.3 + phase * 1.7), cos(time * 2.6 + phase * 1.3));
    let loose = look.y * frame.air.y * min(high * 0.05 + 0.02, 0.085);
    local += vec3<f32>(gusts.x, 0.0, gusts.y) * (bend + loose * 1.6) + shake * loose * 0.45;
    out.at = plant.foot + local;
    out.position = clip_of(out.at);
    let round = around * way.xz;
    out.way = vec4<f32>(round.x, way.y, round.y, way.w);
    out.uv = uv * 8.0;
    out.layer = i32(round_up(look.x));
    // Bark and stones need to know how far up they are.
    out.color = select(tint(place), vec3<f32>(local.y, plant.turn, part_of(chance(place, 5u))), out.layer >= 8);
    // Fine grades fade where coarser ones start.
    let starts = smoothstep(kind.fade.x, kind.fade.y, plant.far);
    let ends = smoothstep(kind.fade.z, kind.fade.w, plant.far);
    out.look = vec2<f32>(look.w, select(1.0 - ends, -starts, starts < 1.0));
    return out;
}
fn round_up(part: f32) -> f32 {
    return floor(part * 255.0 + 0.5);
}
@fragment
fn plant_color(in: Leaf, @builtin(front_facing) front: bool) -> Surface {
    let dx = dpdx(in.at);
    let dy = dpdy(in.at);
    let du = dpdx(in.uv);
    let dv = dpdy(in.uv);
    if (kind.own.y < 0.0 && !grade_shows(in.look.y, in.position.xy)) {
        discard;
    }
    var way = normalize(in.way.xyz);
    let leaf = in.layer < 8;
    // The directions in which the picture goes over the surface.
    let side = dx * dv.y - dy * du.y;
    let along = dy * du.x - dx * dv.x;
    let long = max(max(dot(side, side), dot(along, along)), 1e-20);
    let scale = inverseSqrt(long);
    let sign = select(-1.0, 1.0, du.x * dv.y - du.y * dv.x > 0.0);
    let eye = normalize(frame.eye.xyz - in.at);
    if (leaf) {
        // Finer than one pixel: pictures that follow each other are put together.
        let color = textureSampleGrad(flora_color, again, in.uv, in.layer, du * 0.55, dv * 0.55);
        let own = textureSampleGrad(flora_surface, again, in.uv, in.layer, du, dv);
        // Far away a whole twig is one pixel, and chance shows the gaps between its leaves.
        let pixels = 512.0 * sqrt(max(dot(du, du), dot(dv, dv)));
        let small = smoothstep(3.0, 14.0, pixels);
        let limits = mix(vec2<f32>(0.3, 0.6), vec2<f32>(0.18, 0.85), small);
        if (color.a < mix(limits.x, limits.y, dots(in.position.yx + 11.0))) {
            discard;
        }
        let bend = own.xy * 2.0 - 1.0;
        way = normalize(way + (side * bend.x + along * bend.y) * scale * sign * 0.55);
        // A leaf that turns its back shows the other side.
        way = normalize(way + eye * max(-dot(way, eye) + 0.05, 0.0) * 1.2);
        return surface(color.rgb * in.color, in.way.w * mix(0.65, 1.0, own.w), way, mix(0.5, 0.9, small),
            in.look.x * mix(0.5, 1.0, own.z) * 0.9);
    }
    let layer = in.layer - 2;
    let stone = in.layer == 12;
    var first = in.uv;
    var du_own = du;
    var dv_own = dv;
    var right = side * scale * sign;
    var down = along * scale * sign;
    if (stone) {
        // A stone takes its picture from the side that it faces; between two sides chance decides.
        let parts = pow(abs(way), vec3<f32>(5.0));
        let pick = dots(in.position.yx + 5.0) * (parts.x + parts.y + parts.z);
        let size = 1.0 / frame.soils[layer].x;
        let at = in.at + in.color.z * 7.0;
        if (pick < parts.x) {
            first = at.zy * size;
            right = vec3<f32>(0.0, 0.0, 1.0);
            down = vec3<f32>(0.0, 1.0, 0.0);
        } else if (pick < parts.x + parts.y) {
            first = at.xz * size;
            right = vec3<f32>(1.0, 0.0, 0.0);
            down = vec3<f32>(0.0, 0.0, 1.0);
        } else {
            first = at.xy * size;
            right = vec3<f32>(1.0, 0.0, 0.0);
            down = vec3<f32>(0.0, 1.0, 0.0);
        }
        du_own = vec2<f32>(dot(dx, right), dot(dx, down)) * size;
        dv_own = vec2<f32>(dot(dy, right), dot(dy, down)) * size;
    }
    var uv = first;
    let far = distance(frame.eye.xyz, in.at);
    let depth = frame.soils[layer].y * (1.0 - smoothstep(6.0, 11.0, far));
    if (depth > 0.001) {
        // The view goes on into the bark. One picture is about as wide as it says.
        let across = vec3<f32>(dot(eye, right), dot(eye, down), max(dot(eye, way), 0.25));
        let most = across.xy / across.z * depth / frame.soils[layer].x;
        let dot = dots(in.position.xy);
        for (var i = 0.0; i < 10.0; i += 1.0) {
            let t = (i + dot) / 10.0;
            uv = first - most * t;
            if (1.0 - t <= textureSampleGrad(soil_high, again, uv, layer, du_own, dv_own).x) {
                break;
            }
        }
    }
    let color = textureSampleGrad(soil_color, again, uv, layer, du_own, dv_own);
    let bend = textureSampleGrad(soil_way, again, uv, layer, du_own, dv_own).xy * 2.0 - 1.0;
    let rough = textureSampleGrad(soil_high, again, uv, layer, du_own, dv_own).y;
    way = normalize(way + (right * bend.x + down * bend.y) * 1.3);
    // Moss grows at the foot of trees and on the top of stones, more on one side.
    let patchy = textureSampleGrad(grain, again, in.at.xz * 0.21 + vec2<f32>(in.at.y * 0.17, in.color.y),
            dx.xz * 0.21, dy.xz * 0.21).b;
    let damp = select(1.5 - in.color.x + way.z * 0.7, (way.y - 0.35) * 2.2, stone);
    let moss = smoothstep(0.35, 0.95, damp * 0.55 + (patchy - 0.5) * 2.0) * 0.85;
    let fine = textureSampleGrad(grain, again, in.at.xz * 1.9 + in.at.y * 1.3, dx.xz * 1.9, dy.xz * 1.9).b;
    let green = vec3<f32>(0.072, 0.094, 0.022) * mix(0.45, 1.5, fine);
    // Small things are too low for shade at their foot and for moss.
    let low = kind.own.x < 0.15;
    let foot = select(mix(0.45, 1.0, smoothstep(-0.1, 0.6, in.color.x)), 1.0, low);
    var own = mix(color.rgb, green, select(moss, 0.0, low));
    if (stone) {
        // Gray, brown and reddish ones lie beside each other.
        let gray = dot(color.rgb, vec3<f32>(0.3, 0.5, 0.2));
        let kinds = mix(vec3<f32>(1.22, 1.0, 0.74), vec3<f32>(1.06, 1.0, 0.92), smoothstep(0.25, 0.6, in.color.z));
        let pebble = mix(0.16, gray, 0.55) * kinds * mix(0.6, 1.4, fract(in.color.z * 7.3));
        own = select(own, pebble, low);
    }
    return surface(own, in.way.w * color.a * foot, way, mix(rough, 0.95, moss), 0.0);
}
// `part` is how much of this grade shows: above 0 where it ends, and below where it starts. The
// neighbour takes exactly the other pixels.
fn grade_shows(part: f32, pixel: vec2<f32>) -> bool {
    let dot = dots(pixel);
    return select((dot < part), (dot >= 1.0 + part), (part <= 0.0));
}

@fragment
fn plant_shade(in: Leaf) {
    let cover = textureSample(flora_color, again, in.uv, min(in.layer, 7)).a;
    if (in.layer < 8 && cover < 0.4) {
        discard;
    }
}

// Pictures of trees from twelve sides and four heights.
const SIDES: f32 = 12.0;
const RISES: f32 = 4.0;
fn rise_of(row: f32) -> f32 {
    return row * 0.465;
}
// Half of the height of the picture of a tree from a height.
fn half_high(size: vec2<f32>, rise: f32) -> f32 {
    return (size.x * cos(rise) + 2.0 * size.y * sin(rise)) * 0.5;
}

struct Picture {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) color: vec3<f32>,
    // Around and up of the view, in pictures; the turn of the tree, and its layer.
    @location(2) @interpolate(flat) origin: vec4<f32>,
    @location(3) @interpolate(flat) shows: f32,
    @location(4) @interpolate(flat) starts: f32,
}
// How many of the trees show at a distance; the others are so small that those stand for them.
fn stay(far: f32) -> f32 {
    return clamp(pow(frame.trees.y / max(far, 1.0), 1.5), 0.02, 1.0);
}
@vertex
fn picture_corner(
    @builtin(vertex_index) index: u32,
    @location(4) place: vec2<u32>,
    @location(5) own: vec4<u32>,
) -> Picture {
    let plant = plant(place, own);
    var out: Picture;
    out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    let shade = kind.own.y >= 0.0;
    var size = plant.size;
    out.shows = 1.0;
    if (!shade) {
        let all = stay(plant.far);
        out.shows = clamp((all - plant.rank) * 12.0 * (1.0 + 4.0 * all) + 0.02, 0.0, 1.0);
        out.starts = smoothstep(kind.fade.x, kind.fade.y, plant.far);
        size *= pow(1.0 / all, 0.22);
        if (out.shows <= 0.0 || out.starts <= 0.0) {
            return out;
        }
    } else if (plant.rank > kind.own.z) {
        return out;
    }
    let pair = kind.trees[plant.model / 2u];
    let model = select(pair.xy, pair.zw, (plant.model & 1u) == 1u);
    let middle = plant.foot + vec3<f32>(0.0, model.x * 0.5 * size, 0.0);
    var back = normalize(frame.eye.xyz - middle);
    if (shade) {
        back = frame.sun.xyz;
    }
    let rise = clamp(asin(clamp(back.y, -1.0, 1.0)), 0.0, 1.5);
    let side = normalize(vec3<f32>(back.z, 0.0, -back.x) + vec3<f32>(1e-5, 0.0, 0.0));
    let up = cross(back, side);
    let corner = vec2<f32>(f32(index == 1u || index == 2u || index == 4u), f32(index > 1u && index != 3u));
    let flat = corner * 2.0 - 1.0;
    let at = middle + (side * flat.x * model.y + up * flat.y * half_high(model, rise)) * size;
    let lean = gust(plant.foot.xz) * corner.y * model.x * size * 0.02;
    out.position = clip_of(at + vec3<f32>(lean.x, 0.0, lean.y));
    out.uv = vec2<f32>(corner.x, 1.0 - corner.y);
    out.color = tint(place);
    let around = (atan2(back.x, back.z) - plant.turn) / (2.0 * PI) * SIDES;
    out.origin = vec4<f32>(around + SIDES * 2.0, rise / 0.465, plant.turn, f32(plant.model));
    return out;
}
// Where in the sheet a pixel is. Between two pictures chance decides, which looks like both.
fn sheet_place(in: Picture, pixel: vec2<f32>) -> vec2<f32> {
    let side = floor(in.origin.x + dots(pixel.yx + 7.0)) % SIDES;
    let row = min(floor(in.origin.y + dots(pixel + 23.0)), RISES - 1.0);
    return (vec2<f32>(side, row) + clamp(in.uv, vec2<f32>(0.004), vec2<f32>(0.996))) / vec2<f32>(SIDES, RISES);
}
@fragment
fn picture_color(in: Picture) -> Surface {
    let level = log2(max(length(dpdx(in.uv) * vec2<f32>(128.0, 192.0)), length(dpdy(in.uv) * vec2<f32>(128.0, 192.0))));
    let at = sheet_place(in, in.position.xy);
    let layer = i32(in.origin.w + 0.5);
    let level_used = clamp(level - 0.3, 0.0, 4.0);
    let color = textureSampleLevel(tree_color, edges, at, layer, level_used);
    if (dots(in.position.xy) < 1.0 - in.starts || dots(in.position.xy + 3.0) >= in.shows || color.a * (1.15 + level_used * 0.12) < mix(0.25, 0.75, dots(in.position.yx + 41.0))) {
        discard;
    }
    let own = textureSampleLevel(tree_surface, edges, at, layer, level_used);
    let way = own.xyz * 2.0 - 1.0;
    let turn = vec2<f32>(sin(in.origin.z), cos(in.origin.z));
    let round = vec3<f32>(way.x * turn.y + way.z * turn.x, way.y, way.z * turn.y - way.x * turn.x);
    // Colors count as roots here, and what is clear holds the average color.
    // The lower side of a crown lies in the shade of the upper one, so that each stands by itself.
    let lower = mix(1.0, 0.3, smoothstep(0.35, 0.9, in.uv.y));
    return surface(color.rgb * color.rgb * in.color, own.w * lower, normalize(round + vec3<f32>(0.0, 0.01, 0.0)), 0.9, 0.42);
}
@fragment
fn picture_shade(in: Picture) {
    let at = sheet_place(in, in.position.xy);
    if (textureSampleLevel(tree_color, edges, at, i32(in.origin.w + 0.5), 0.0).a < 0.5) {
        discard;
    }
}

// Painting those pictures: the tree stands at the origin and the view comes from far away.
@vertex
fn paint_corner(
    @builtin(instance_index) which: u32,
    @location(0) at: vec3<f32>,
    @location(1) way: vec4<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) look: vec4<f32>,
) -> Leaf {
    var out: Leaf;
    let side = f32(which % 12u);
    let row = f32(which / 12u);
    let angle = side / SIDES * 2.0 * PI;
    let rise = rise_of(row);
    let back = vec3<f32>(sin(angle) * cos(rise), sin(rise), cos(angle) * cos(rise));
    let right = vec3<f32>(cos(angle), 0.0, -sin(angle));
    let up = cross(back, right);
    let size = kind.trees[0].xy;
    let origin = at - vec3<f32>(0.0, size.x * 0.5, 0.0);
    let flat = vec2<f32>(dot(origin, right) / size.y, dot(origin, up) / half_high(size, rise));
    let sheet = (vec2<f32>(side, row) + vec2<f32>(flat.x, -flat.y) * 0.5 + 0.5) / vec2<f32>(SIDES, RISES);
    out.position = vec4<f32>(sheet.x * 2.0 - 1.0, 1.0 - sheet.y * 2.0, dot(origin, back) / (size.x * 3.0) + 0.5, 1.0);
    out.at = at;
    out.way = way;
    out.uv = uv * 8.0;
    out.layer = i32(round_up(look.x));
    out.color = back;
    out.look = vec2<f32>(look.w, 0.0);
    return out;
}
@fragment
fn paint_color(in: Leaf) -> Surface {
    let leaf = in.layer < 8;
    let bark = textureSampleLevel(soil_color, again, in.uv, max(in.layer - 2, 0), 3.0);
    let color = select(vec4<f32>(bark.rgb, 1.0), textureSampleLevel(flora_color, again, in.uv, min(in.layer, 7), 1.0), leaf);
    if (color.a < 0.45 || in.at.y < 0.0) {
        discard;
    }
    let open = select(bark.a, textureSampleLevel(flora_surface, again, in.uv, min(in.layer, 7), 1.0).w, leaf);
    var way = normalize(in.way.xyz);
    way = normalize(way + in.color * max(-dot(way, in.color) + 0.05, 0.0) * 1.2);
    return Surface(vec4<f32>(sqrt(color.rgb), 1.0), vec4<f32>(way * 0.5 + 0.5, in.way.w * mix(0.65, 1.0, open)));
}
