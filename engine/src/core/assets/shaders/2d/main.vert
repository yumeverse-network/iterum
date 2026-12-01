#version 450

layout(location = 0) in vec3 in_position;
layout(location = 1) in vec3 in_normal;

layout(set = 0, binding = 0) uniform SceneUniform {
    mat4 view_proj;
    mat4 inv_view_proj;
    vec4 viewport;
    vec4 sky_color;
    uvec4 light_count;
    vec4 lights[16];
    vec4 space;
} scene;

layout(set = 1, binding = 0) uniform ModelUniform {
    mat4 model;
    vec4 emissive;
} object;

void main() {
    gl_Position = scene.view_proj * object.model * vec4(in_position, 1.0);
}