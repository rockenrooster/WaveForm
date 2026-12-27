#version 330 core
// Adds one sub-sample that was drawn on a sheet of its own to its picture (engine/gpu/src/field.rs).
uniform sampler2D u_sheet;
uniform float u_weight;      // this sub-sample's share
out vec4 o;

void main(){ o = texelFetch(u_sheet, ivec2(gl_FragCoord.xy), 0) * u_weight; }
