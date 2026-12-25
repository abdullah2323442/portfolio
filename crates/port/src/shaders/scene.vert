#version 300 es
precision highp float;
layout(location = 0) in vec3 aPos;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec3 iPos;
layout(location = 3) in vec3 iSize;
layout(location = 4) in vec3 iColor;
layout(location = 5) in vec3 iKind; // material, label, glow
uniform mat4 uView;
uniform mat4 uSun;
out vec3 vWorld;
out vec3 vNormal;
out vec3 vUnit;
out vec4 vShadow;
flat out vec3 vSize;
flat out vec3 vColor;
flat out vec3 vKind;
void main() {
  vec3 world = aPos * iSize + iPos;
  vWorld = world;
  vNormal = aNormal;
  vUnit = aPos + 0.5;
  vSize = iSize;
  vColor = iColor;
  vKind = iKind;
  vShadow = uSun * vec4(world + aNormal * 0.05, 1.0);
  gl_Position = uView * vec4(world, 1.0);
}
