#version 300 es
precision highp float;

layout(location = 0) in vec3 aAt;
layout(location = 1) in vec3 aNormal;
layout(location = 2) in vec4 aPaint;
// One flower, tree or cloud. Slots 3 to 5 belong to the particles.
layout(location = 6) in vec4 iPlace;  // position, yaw
layout(location = 7) in vec4 iGrow;   // size, where on the road it wakes, seed, sway
layout(location = 8) in vec4 iTint;

uniform mat4 uModel, uView;
uniform vec3 uEye, uSun;
uniform vec4 uCar;      // position, direction
uniform float uTime, uHead, uGust;
uniform highp int uMode;      // 0 solid, 1 ground, 2 shadow, 3 planted by a visitor

out vec3 vWorld, vNormal;
out vec4 vPaint;

const float BEND = 0.0011;  // must match ride.rs

void main() {
  // Things spring out of the ground a little past their size, then settle.
  float g = clamp(uMode == 3 ? (uTime - iGrow.y) * 1.3 : (uHead - iGrow.y) / 9.0, 0.0, 1.0);
  g = 1.0 - exp(-6.0 * g) * cos(9.5 * g);
  vec3 p = aAt * iGrow.x * g;
  float s = sin(iPlace.w), c = cos(iPlace.w);
  mat3 turn = mat3(c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c);
  p = turn * p;
  vec3 world = (uModel * vec4(p, 1.0)).xyz + iPlace.xyz;

  // Wind, and the draught of the passing rickshaw.
  float tall = p.y * iGrow.w;
  world.x += tall * 0.09 * sin(uTime * 1.7 + iGrow.z * 6.28 + iPlace.x * 0.35);
  world.z += tall * 0.06 * cos(uTime * 1.3 + iGrow.z * 6.28);
  vec2 away = iPlace.xz - uCar.xy;
  world.xz += normalize(away + 0.001) * tall * uGust * exp(-dot(away, away) * 0.045);

  if (uMode == 2) {
    world.xz -= uSun.xz * (world.y / uSun.y);
    world.y = 0.02;
  }
  vWorld = world;
  vNormal = turn * aNormal;
  vNormal = mat3(uModel) * vNormal;
  vPaint = abs(aPaint.a - 0.5) < 0.2 ? vec4(iTint.rgb, step(1.5, iTint.a)) : aPaint;
  // Cloth, in the colour of whoever wears it: as light as it was, not as red.
  if (iTint.a < 0.5 && abs(aPaint.a - 0.282) < 0.01) vPaint.rgb = iTint.rgb * dot(aPaint.rgb, vec3(1.53, 0.77, 0.26));

  // The world is a gentle ball: what lies ahead rises over its edge.
  vec2 far = world.xz - uEye.xz;
  world.y -= dot(far, far) * BEND;
  gl_Position = uView * vec4(world, 1.0);
}
