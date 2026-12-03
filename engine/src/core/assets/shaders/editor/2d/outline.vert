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
} scene;

layout(std140, set = 1, binding = 0) uniform Model {
    mat4 model;
    vec4 emissive;
} pc;

const float OUTLINE_WIDTH = 0.05;

void main() {
    mat2 m2 = mat2(pc.model);

    mat2 normal_matrix = mat2(m2[1][1], -m2[0][1],
                             -m2[1][0],  m2[0][0]);
    vec2 world_normal = normal_matrix * normal;
    float len = length(world_normal);
    world_normal = len > 0.0 ? world_normal / len : vec2(0.0);

    vec4 world_position = pc.model * vec4(position, 0.0, 1.0);
    world_position.xy += world_normal * OUTLINE_WIDTH;

    gl_Position = scene.view_proj * world_position;
}