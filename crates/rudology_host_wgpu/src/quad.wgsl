struct Globals {
    world_size: vec2<f32>,
    _padding: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

struct VertexInput {
    @location(0) local_position: vec2<f32>,
    @location(1) instance_position: vec2<f32>,
    @location(2) instance_size: vec2<f32>,
    @location(3) instance_color: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    let world_position = input.instance_position + input.local_position * input.instance_size;
    let x = world_position.x / globals.world_size.x * 2.0 - 1.0;
    let y = 1.0 - world_position.y / globals.world_size.y * 2.0;

    var output: VertexOutput;
    output.clip_position = vec4<f32>(x, y, 0.0, 1.0);
    output.color = input.instance_color;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return input.color;
}
