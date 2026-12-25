#version 300 es
precision highp float;

// The same particle in the shape being left (A) and the one being formed (B).
layout(location = 0) in vec4 aPlaceA;   // position, size
layout(location = 1) in vec4 aTravelA;  // path, phase
layout(location = 2) in vec4 aLookA;    // tone, hot, seed, motion
layout(location = 3) in vec4 aPlaceB;
layout(location = 4) in vec4 aTravelB;
layout(location = 5) in vec4 aLookB;

uniform mat3 uPoseA, uPoseB;
uniform vec3 uOffsetA, uOffsetB;
uniform float uWobbleA, uWobbleB;
uniform float uMix, uTime, uBirth, uPixels, uPush;
uniform vec2 uLens;     // half the visible width and height, at distance 1
uniform vec2 uPointer;  // -1..1
uniform vec3 uRipple;   // -1..1, seconds since the click
uniform vec2 uPhoto;    // how far the photo has replaced the dots; 1 if it belongs to B

out vec2 vLook;
out float vAlpha;
out float vCovered;     // hidden wherever the photo shows

const float UNIT = 8.0;       // must match renderer.rs
const float DISTANCE = 6.0;   // must match renderer.rs

struct Dot { vec3 at; float size; vec2 look; };

Dot place(vec4 where, vec4 travel, vec4 look, mat3 pose, vec3 offset, float wobble) {
  vec3 p = where.xyz * UNIT, path = travel.xyz * UNIT;
  Dot d;
  d.size = where.w * UNIT;
  d.look = look.xy;
  if (look.w > 0.25) {
    float f = fract(travel.w + uTime * 0.14);
    p += vec3(path.x * f, path.yz * smoothstep(0.0, 1.0, f));
    d.size *= smoothstep(0.0, 0.05, f) * smoothstep(1.0, 0.95, f);
  }
  p += wobble * vec3(sin(p.y * 2.3 + uTime), sin(p.z * 3.1 + p.x * 2.0 + uTime * 0.8), sin(p.x * 2.7 + uTime * 1.1));
  d.at = pose * p + offset;
  return d;
}

void main() {
  float seed = aLookA.z;
  float t = smoothstep(0.0, 1.0, clamp(uMix * 1.6 - seed * 0.6, 0.0, 1.0));
  Dot a = place(aPlaceA, aTravelA, aLookA, uPoseA, uOffsetA, uWobbleA);
  Dot b = place(aPlaceB, aTravelB, aLookB, uPoseB, uOffsetB, uWobbleB);
  vec3 p = mix(a.at, b.at, t);

  // Between shapes the particles are carried by a slow current.
  float loose = sin(t * 3.14159265);
  vec3 drift = vec3(
    sin(p.y * 1.9 + seed * 9.0 + uTime * 0.3),
    sin(p.z * 1.7 + p.x * 1.3 + seed * 5.0),
    sin(p.x * 2.1 + seed * 13.0 - uTime * 0.2));
  p += drift * loose * (0.25 + seed * 0.55);

  // Arrival: they gather from a wide cloud around the first shape.
  float born = smoothstep(0.0, 1.0, clamp(uBirth * 1.7 - fract(seed * 7.31) * 0.7, 0.0, 1.0));
  vec3 far = vec3(sin(seed * 91.0) * 4.5, sin(seed * 57.0 + 1.0) * 2.8, sin(seed * 33.0) * 3.0);
  p = mix(p * 0.4 + far, p, born);

  float depth = DISTANCE - p.z;
  vec2 screen = p.xy / (uLens * depth);

  // The pointer lights up the particles; a click sends a ring through them.
  vec2 square = vec2(uLens.x / uLens.y, 1.0);
  vec2 away = (screen - uPointer) * square;
  float reach = length(away) + 1e-4;
  float push = exp(-reach * reach * 45.0) * uPush;
  screen += away / reach * push * 0.01 / square;
  vec2 fromClick = (screen - uRipple.xy) * square;
  float ring = length(fromClick) + 1e-4;
  float wave = exp(-pow((ring - uRipple.z * 1.5) * 7.0, 2.0)) * exp(-uRipple.z * 1.8);
  screen += fromClick / ring * wave * 0.09 / square;

  // Must match the fade in photo.frag.
  float up = uPhoto.y > 0.5 ? aPlaceB.y * UNIT : aPlaceA.y * UNIT;
  vCovered = uPhoto.x * smoothstep(-1.45, -0.95, up);

  vLook = mix(a.look, b.look, t);
  vLook.x = clamp(vLook.x + wave * 0.6, 0.0, 1.0);
  vLook.y = clamp(vLook.y + push * 0.8, 0.0, 1.0);

  // Out of focus means larger and fainter, like a real lens.
  float size = mix(a.size, b.size, t) * uPixels * DISTANCE / depth;
  float blur = max(abs(p.z) - 0.9, 0.0) * uPixels * 2.2 + (1.0 - born) * uPixels * 3.0;
  float drawn = max(size + blur, 1.0);
  vAlpha = min(size * size / (drawn * drawn), 1.0) * smoothstep(0.0, 0.25, born) * step(0.02, size);
  gl_PointSize = min(drawn, 64.0);
  gl_Position = vec4(screen, 0.0, 1.0);
}
