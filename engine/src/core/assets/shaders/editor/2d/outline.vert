#version 460

layout(location = 0) in vec2 position;
layout(location = 1) in vec2 normal;

layout(std140, set = 0, binding = 0) uniform Scene {
    mat4 view_proj;
    mat4 inv_view_proj;
    vec4 viewport;
    vec4 sky_top;
    vec4 sky_bottom;
    uvec4 light_count;
    vec4 space;
};

layout(std140, set = 1, binding = 0) uniform Model {
    mat4 model;
    vec4 emissive;
} pc;

const float OUTLINE_WIDTH = 0.05;

void main() {
    mat2 m2 = mat2(pc.model);

    float scale = (length(m2[0]) + length(m2[1])) / 2.0;

    vec2 world_normal = normalize(m2 * normal);

    vec4 world_position = pc.model * vec4(position, 0.0, 1.0);
    world_position.xy += world_normal * OUTLINE_WIDTH * scale;

    gl_Position = view_proj * world_position;
}