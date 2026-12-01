#version 460

layout(location = 0) out vec4 out_color;

const int MAX_LIGHTS = 8;

struct Light {
    vec4 position;
    vec4 color_power;
};

layout(std140, set = 0, binding = 0) uniform Scene {
    mat4 view_proj;
    mat4 inv_view_proj;
    vec4 viewport;
    vec4 sky_color;
    uvec4 light_count;
    Light lights[MAX_LIGHTS];
    vec4 space;
};

void main() {
    out_color = sky_color;
}