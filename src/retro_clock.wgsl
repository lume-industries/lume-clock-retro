const MODE_STARFIELD: f32 = 0.0;
const MODE_SOLID: f32 = 1.0;
const MODE_ACCENT: f32 = 2.0;
const MODE_FONT: f32 = 3.0;

const VIRTUAL_WIDTH: f32 = 320.0;
const VIRTUAL_HEIGHT: f32 = 240.0;
const TAU: f32 = 6.28318530718;

fn hash01(n: f32) -> f32 {
    return fract(sin(n * 127.1) * 43758.5453);
}

fn mode_is(mode: f32, expected: f32) -> bool {
    return abs(mode - expected) < 0.25;
}

@vertex
fn vs_main(in: VzglydVertexInput) -> VzglydVertexOutput {
    var out: VzglydVertexOutput;
    out.clip_pos = vec4<f32>(in.position, 1.0);
    out.tex_coords = in.tex_coords;
    out.color = in.color;
    out.mode = in.mode;
    return out;
}

fn starfield_color(uv: vec2<f32>) -> vec4<f32> {
    let px = floor(vec2<f32>(uv.x * VIRTUAL_WIDTH, uv.y * VIRTUAL_HEIGHT));
    var col = vec3<f32>(0.02, 0.02, 0.08);

    for (var i: i32 = 0; i < 50; i = i + 1) {
        let fi = f32(i);
        let bx = floor(hash01(fi * 1.1) * VIRTUAL_WIDTH);
        let by = hash01(fi * 7.3) * VIRTUAL_HEIGHT;
        let spd = 3.0 + hash01(fi * 2.3) * 12.0;
        let brt = 0.3 + hash01(fi * 3.7) * 0.7;
        let phs = hash01(fi * 5.1) * TAU;
        let sy = floor((by + spd * u.time) % VIRTUAL_HEIGHT);

        if (abs(px.x - bx) < 0.5 && abs(px.y - sy) < 0.5) {
            let tw = 0.5 + 0.5 * sin(u.time * 3.0 + phs);
            col = vec3<f32>(brt * tw);
        }
    }

    let moon_center = vec2<f32>(VIRTUAL_WIDTH - 35.0, 25.0);
    let moon_dist = distance(px, moon_center);
    if (moon_dist <= 6.0) {
        let occluder = distance(px, moon_center + vec2<f32>(3.0, 0.0));
        if (occluder <= 5.0) {
            col = vec3<f32>(0.02, 0.02, 0.08);
        } else {
            col = vec3<f32>(0.85, 0.85, 0.70);
        }
    }

    let scanline = 0.97 - 0.03 * select(0.0, 1.0, fract(px.y * 0.5) >= 0.5);
    return vec4<f32>(col * scanline, 1.0);
}

@fragment
fn fs_main(in: VzglydVertexOutput) -> @location(0) vec4<f32> {
    if (mode_is(in.mode, MODE_FONT)) {
        let alpha = textureSample(t_font, s_font, in.tex_coords).a;
        return vec4<f32>(in.color.rgb, in.color.a * alpha);
    }

    if (mode_is(in.mode, MODE_STARFIELD)) {
        return starfield_color(in.tex_coords);
    }

    if (mode_is(in.mode, MODE_ACCENT)) {
        let shimmer = 0.88 + 0.12 * sin(u.time * 1.4 + in.tex_coords.x * 12.0);
        return vec4<f32>(in.color.rgb * shimmer, in.color.a);
    }

    if (mode_is(in.mode, MODE_SOLID)) {
        return in.color;
    }

    return in.color;
}
