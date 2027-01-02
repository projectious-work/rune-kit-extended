// At half size: beams of light, shade in corners and the shadows of small things.
fn depth_at(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(shown_depth));
    return textureLoad(shown_depth, vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * size), 0);
}
@fragment
fn thin(in: Corner) -> @location(0) vec4<f32> {
    let depth = depth_at(in.uv);
    let ray = way_of(in.uv);
    let long = length(ray);
    let dot = dots(in.position.xy);
    let z = select(400.0, frame.eye.w / max(depth, 1e-9), depth > 0.0);
    // How much of the way is in the sun.
    let far = min(z * long, 110.0);
    var beams = 0.0;
    var sum = 0.0;
    for (var i = 0; i < 12; i++) {
        let t = pow((f32(i) + dot) / 12.0, 1.5) * far;
        let weight = sqrt((f32(i) + 0.5) / 12.0);
        let at = frame.eye.xyz + ray / long * t;
        let own = shaded(at, dot);
        var lit = 1.0;
        if (own.which < 3) {
            lit = textureSampleCompareLevel(shades, nearer, own.at.xy, own.which, own.at.z);
            lit = max(lit, gaps(at));
        }
        beams += lit * weight;
        sum += weight;
    }
    beams /= sum;
    if (depth <= 0.0) {
        return vec4<f32>(beams, 1.0, 1.0, 1.0);
    }
    let place = frame.eye.xyz + ray * z;
    let pixel = 1.0 / vec2<f32>(textureDimensions(shown_depth));
    // The direction of the surface from its neighbours.
    let way = unfolded(textureLoad(shown_way, vec2<i32>(in.uv * vec2<f32>(textureDimensions(shown_depth))), 0).xy);
    var shut = 0.0;
    let reach = 0.55;
    let wide = min(reach / (z * frame.up.w * 2.0), 0.12);
    for (var i = 0; i < 9; i++) {
        // Every third one looks further, for the shade inside of crowns and under bushes.
        let wider = select(1.0, 4.0, i % 3 == 2);
        let r = sqrt((f32(i) + 0.3 + dot * 0.7) / 9.0) * wider;
        let angle = f32(i) * 2.4 + dot * 6.283;
        let uv = in.uv + vec2<f32>(cos(angle) * frame.up.w / frame.right.w, sin(angle)) * r * wide;
        let other = depth_at(uv);
        if (other <= 0.0) {
            continue;
        }
        let to = frame.eye.xyz + way_of(uv) * (frame.eye.w / other) - place;
        let length2 = dot_of(to, to);
        let rise = dot_of(to, way) / sqrt(length2 + 1e-5) - 0.12;
        shut += max(rise, 0.0) * smoothstep(reach * reach * 4.0 * wider * wider, 0.0, length2);
    }
    let open = pow(clamp(1.0 - shut / 9.0 * 2.3, 0.0, 1.0), 1.35);
    // Small things cast shadows that the pictures of shadows do not have.
    var sun = 1.0;
    if (z < 70.0) {
        let length = min(0.05 + z * 0.02, 0.7);
        for (var i = 0; i < 9; i++) {
            let t = (f32(i) + 0.2 + dot) / 9.0;
            let at = place + way * 0.006 * z * 0.2 + frame.sun.xyz * length * t;
            let clip = frame.clip * vec4<f32>(at, 1.0);
            let uv = vec2<f32>(clip.x, -clip.y) / clip.w * 0.5 + 0.5;
            let other = depth_at(uv);
            let behind = clip.w - frame.eye.w / max(other, 1e-9);
            if (other > 0.0 && behind > 0.008 + z * 0.0015 && behind < 0.12 + length * 0.5) {
                sun = mix(0.12, 1.0, t * 0.6);
                break;
            }
        }
    }
    return vec4<f32>(beams, open, sun, 1.0);
}
