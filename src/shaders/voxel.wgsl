struct Uniforms {
    view_proj: mat4x4<f32>,
    model: mat4x4<f32>,
    sky_color: vec4<f32>,
    // x=daylight 0..1, y=ambient, z=unused, w=unused
    light_params: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

@group(0) @binding(1)
var block_atlas: texture_2d<f32>;

@group(0) @binding(2)
var block_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) ao: f32,
    @location(4) light: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) world_pos: vec3<f32>,
    @location(3) ao: f32,
    @location(4) light: f32,
}

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world = uniforms.model * vec4<f32>(input.position, 1.0);
    out.clip_position = uniforms.view_proj * world;
    out.uv = input.uv;
    out.normal = (uniforms.model * vec4<f32>(input.normal, 0.0)).xyz;
    out.world_pos = world.xyz;
    out.ao = input.ao;
    out.light = input.light;
    return out;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let tex = textureSample(block_atlas, block_sampler, input.uv);
    if tex.a < 0.1 {
        discard;
    }

    let n = normalize(input.normal);
    let daylight = uniforms.light_params.x;
    let ambient_base = uniforms.light_params.y;

    // Multiplicateurs de face façon Minecraft
    var face = 0.8;
    if n.y > 0.5 {
        face = 1.0;
    } else if n.y < -0.5 {
        face = 0.55;
    } else if abs(n.x) > 0.5 {
        face = 0.7;
    }

    let sky = input.light * daylight;
    let block_min = 0.12;
    let shade = max(sky, block_min) * input.ao * face;
    let ambient = ambient_base * input.ao;
    let lit = tex.rgb * (ambient + shade * 0.85);

    let fog_start = 90.0;
    let fog_end = 230.0;
    let dist = length(input.world_pos);
    let fog = clamp((dist - fog_start) / (fog_end - fog_start), 0.0, 1.0);

    let final_color = mix(lit, uniforms.sky_color.rgb, fog);
    return vec4<f32>(final_color, tex.a);
}
