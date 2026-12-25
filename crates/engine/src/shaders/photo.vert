#version 300 es
precision highp float;

// The portrait photo, standing exactly where the portrait dots stand.
uniform mat3 uPose;
uniform vec3 uOffset;
uniform vec2 uLens;
out vec2 vAt;

void main() {
  vAt = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  vec3 p = uPose * vec3((vAt - 0.5) * 3.0, 0.0) + uOffset;
  gl_Position = vec4(p.xy / uLens, 0.0, 6.0 - p.z);  // DISTANCE in points.vert
}
