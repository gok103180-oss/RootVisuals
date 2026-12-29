// Sky drawn along each view ray; the sun, moon, stars and clouds go over it.
override style: u32 = 0u;
override brightness: f32 = 1.0;
override speed: f32 = 1.0;
override stars: f32 = 1.0;
override hue: f32 = 0.0;
override follow_day: bool = false;

fn hash3(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.yzx + vec3<f32>(33.33));
    return fract((q.x + q.y) * q.z);
}

fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let a = mix(hash3(i), hash3(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let b = mix(hash3(i + vec3<f32>(0.0, 1.0, 0.0)), hash3(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let c = mix(hash3(i + vec3<f32>(0.0, 0.0, 1.0)), hash3(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let d = mix(hash3(i + vec3<f32>(0.0, 1.0, 1.0)), hash3(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}

// Four octaves: enough detail and cheap enough for a phone.
fn clouds(p: vec3<f32>) -> f32 {
    var sum = noise3(p) * 0.5;
    sum += noise3(p * 2.03) * 0.25;
    sum += noise3(p * 4.01) * 0.125;
    sum += noise3(p * 8.05) * 0.0625;
    return sum;
}

fn star_field(d: vec3<f32>, t: f32) -> f32 {
    let p = d * 140.0;
    let cell = floor(p);
    let h = hash3(cell);
    if h < 0.985 {
        return 0.0;
    }
    let dot_shape = 1.0 - smoothstep(0.1, 0.45, length(fract(p) - vec3<f32>(0.5)));
    let twinkle = 0.65 + 0.35 * sin(t * 3.0 + h * 600.0);
    return dot_shape * twinkle;
}

// Turns a colour around the grey axis.
fn shift_hue(c: vec3<f32>, turn: f32) -> vec3<f32> {
    let k = vec3<f32>(0.57735);
    let angle = turn * 6.2831853;
    let cs = cos(angle);
    return max(c * cs + cross(k, c) * sin(angle) + k * dot(k, c) * (1.0 - cs), vec3<f32>(0.0));
}

fn galaxy(d: vec3<f32>, t: f32) -> vec3<f32> {
    var color = mix(vec3<f32>(0.03, 0.03, 0.09), vec3<f32>(0.005, 0.005, 0.02), max(d.y, 0.0));
    // A tilted band across the whole sky.
    let off = dot(d, normalize(vec3<f32>(0.45, 0.7, -0.55)));
    let band = exp(-off * off * 14.0);
    let dust = clouds(d * 4.0 + vec3<f32>(t * 0.01));
    color += vec3<f32>(0.35, 0.22, 0.6) * band * dust * dust * 1.6;
    color += vec3<f32>(0.1, 0.35, 0.55) * band * band * clouds(d * 9.0) * 0.5;
    color += vec3<f32>(star_field(d, t) * stars);
    return color;
}

fn aurora(d: vec3<f32>, t: f32) -> vec3<f32> {
    var color = mix(vec3<f32>(0.03, 0.08, 0.13), vec3<f32>(0.005, 0.01, 0.04), max(d.y, 0.0));
    color += vec3<f32>(star_field(d, t) * stars * 0.8);
    let height = smoothstep(0.02, 0.25, d.y) * (1.0 - smoothstep(0.45, 0.9, d.y));
    let around = d.xz / max(d.y + 0.35, 0.2);
    for (var i = 0; i < 2; i++) {
        let k = f32(i);
        let wave = clouds(vec3<f32>(around * (1.3 + k), t * 0.08 + k * 7.0));
        let ribbon = pow(max(1.0 - abs(wave - 0.47) * 6.0, 0.0), 2.0);
        let tint = mix(vec3<f32>(0.1, 0.95, 0.55), vec3<f32>(0.45, 0.25, 0.95), smoothstep(0.15, 0.55, d.y + k * 0.15));
        color += tint * ribbon * height * (0.8 - k * 0.25);
    }
    return color;
}

fn synthwave(d: vec3<f32>, t: f32) -> vec3<f32> {
    let up = max(d.y, 0.0);
    var color = mix(vec3<f32>(0.95, 0.25, 0.55), vec3<f32>(0.22, 0.05, 0.38), smoothstep(0.0, 0.25, up));
    color = mix(color, vec3<f32>(0.03, 0.01, 0.12), smoothstep(0.25, 0.8, up));
    // A striped sun low in the south.
    let toward = vec3<f32>(d.x, d.y - 0.196, d.z - 0.981);
    let dist = length(toward);
    let disc = 1.0 - smoothstep(0.2, 0.21, dist);
    let low = (0.196 - d.y) / 0.21;
    var stripe = 1.0;
    if low > 0.0 && fract(low * 6.0 - t * 0.15) < 0.35 {
        stripe = 0.0;
    }
    let sun_color = mix(vec3<f32>(1.0, 0.92, 0.3), vec3<f32>(1.0, 0.2, 0.5), clamp(low * 0.5 + 0.5, 0.0, 1.0));
    color = mix(color, sun_color, disc * stripe);
    color += vec3<f32>(1.0, 0.3, 0.6) * exp(-dist * 7.0) * 0.35;
    color += vec3<f32>(star_field(d, t) * stars * smoothstep(0.3, 0.6, up));
    return color;
}

fn sunset(d: vec3<f32>, t: f32) -> vec3<f32> {
    let up = max(d.y, 0.0);
    var color = mix(vec3<f32>(1.0, 0.62, 0.3), vec3<f32>(0.85, 0.35, 0.45), smoothstep(0.0, 0.2, up));
    color = mix(color, vec3<f32>(0.18, 0.2, 0.45), smoothstep(0.2, 0.75, up));
    let p = vec3<f32>(d.x, d.y * 4.0, d.z) * 2.5 + vec3<f32>(t * 0.02, 0.0, 0.0);
    let cover = smoothstep(0.45, 0.75, clouds(p)) * smoothstep(0.02, 0.2, up) * (1.0 - smoothstep(0.5, 0.8, up));
    color = mix(color, vec3<f32>(1.0, 0.7, 0.55), cover * 0.7);
    color += vec3<f32>(star_field(d, t) * stars * smoothstep(0.55, 0.9, up));
    return color;
}

fn nebula(d: vec3<f32>, t: f32) -> vec3<f32> {
    let drift = vec3<f32>(t * 0.012, t * 0.008, 0.0);
    let a = clouds(d * 2.5 + drift);
    let b = clouds(d * 3.5 - drift + vec3<f32>(11.0));
    var color = vec3<f32>(0.015, 0.008, 0.035);
    color += vec3<f32>(0.8, 0.12, 0.55) * pow(max(a - 0.3, 0.0) * 1.8, 2.0);
    color += vec3<f32>(0.08, 0.45, 0.9) * pow(max(b - 0.32, 0.0) * 1.8, 2.0);
    color += vec3<f32>(star_field(d, t) * stars);
    return color;
}

fn sky(input: SkyInput) -> vec4<f32> {
    let d = normalize(input.direction);
    let t = frame.time * speed;
    var color: vec3<f32>;
    switch style {
        case 0u: { color = galaxy(d, t); }
        case 1u: { color = aurora(d, t); }
        case 2u: { color = synthwave(d, t); }
        case 3u: { color = sunset(d, t); }
        case 4u: { color = nebula(d, t); }
        default: {
            // Vanilla's sky, pushed towards the chosen hue.
            color = mix(input.color.rgb, input.color.rgb * vec3<f32>(1.35, 0.7, 1.3), 0.8);
        }
    }
    color = shift_hue(color, hue) * brightness;
    if follow_day {
        color *= mix(0.35, 1.0, smoothstep(-0.15, 0.2, frame.sun_direction.y));
    }
    return vec4<f32>(color, input.color.a);
}
