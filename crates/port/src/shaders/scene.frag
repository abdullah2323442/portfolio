#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 vWorld;
in vec3 vNormal;
in vec3 vUnit;
in vec4 vShadow;
flat in vec3 vSize;
flat in vec3 vColor;
flat in vec3 vKind;
uniform vec3 uEye;
uniform vec3 uSunDir;
uniform float uNight;
uniform float uTime;
uniform vec3 uLamps[4];
uniform sampler2D uLabels;
uniform sampler2DShadow uShadow;
out vec4 color;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x),
             mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}

float sunlight() {
  vec3 p = vShadow.xyz * 0.5 + 0.5;
  if (any(lessThan(p, vec3(0.0))) || any(greaterThan(p, vec3(1.0)))) return 1.0;
  vec2 texel = 1.0 / vec2(textureSize(uShadow, 0));
  float sum = 0.0;
  for (int x = -1; x <= 1; x++)
    for (int y = -1; y <= 1; y++)
      sum += texture(uShadow, vec3(p.xy + vec2(x, y) * texel, p.z - 0.0012));
  return sum / 9.0;
}

vec3 horizon() { return mix(vec3(0.63, 0.77, 0.82), vec3(0.014, 0.034, 0.066), uNight); }

// Painted line: 1 inside `width` of zero, antialiased.
float line(float d, float width) {
  float w = fwidth(d);
  return 1.0 - smoothstep(width - w, width + w, abs(d));
}

void main() {
  int material = int(vKind.x + 0.5);
  vec3 n = normalize(vNormal);
  vec3 toEye = uEye - vWorld;
  float dist = length(toEye);
  vec3 view = toEye / dist;
  vec3 base = vColor;
  float gloss = 0.08;
  vec3 emit = vec3(0.0);

  if (material == 4) {
    color = vec4(mix(vec3(0.85), pow(vColor * 1.1, vec3(0.8)), uNight), 1.0);
    return;
  }

  if (material == 1) {
    gloss = 0.25;
    bool side = abs(n.y) < 0.5;
    bool longSide = abs(n.z) > 0.5;
    vec2 uv = longSide ? vUnit.xy : vUnit.zy;
    float width = longSide ? vSize.x : vSize.z;
    vec2 edge = min(uv, 1.0 - uv) * vec2(width, vSize.y);
    float frame = 1.0 - smoothstep(0.07, 0.085, min(edge.x, edge.y));
    if (side) {
      float phase = uv.x * width * 6.2832 / 0.26;
      float fade = 1.0 - smoothstep(0.6, 2.4, fwidth(phase));
      float slope = clamp(sin(phase) * 1.7, -1.0, 1.0) * fade * (1.0 - frame);
      if (vKind.y >= 0.0) slope *= 0.6; // keeps painted names legible
      if (longSide) n = normalize(n + vec3(slope * 0.42, 0.0, 0.0));
      else n = normalize(n + vec3(0.0, 0.0, slope * 0.3));
      base *= 1.0 - 0.13 * frame;
      // Weathering runs down from the top rail.
      float streak = noise(vec2(vWorld.x * 3.0 + vWorld.z * 7.0, vWorld.y * 0.5));
      base *= 0.9 + 0.16 * streak;
    }
    if (vKind.y >= 0.0 && vNormal.z > 0.5) {
      float cell = vKind.y;
      vec2 at = vec2(mod(cell, 4.0), floor(cell / 4.0 + 0.001));
      vec2 inCell = vec2(vUnit.x, 1.0 - vUnit.y);
      float paint = texture(uLabels, (at + inCell) / vec2(4.0, 16.0)).r;
      base = mix(base, vec3(0.93, 0.94, 0.9), paint * 0.96);
    }
    base = mix(base, base * 1.25 + 0.02, vKind.z);
  } else if (material == 2) {
    float grain = noise(vWorld.xz * 0.6) * 0.5 + noise(vWorld.xz * 5.0) * 0.25;
    base *= 0.82 + 0.3 * grain;
    vec2 slab = abs(fract(vWorld.xz / 7.0) - 0.5) * 7.0;
    base *= 1.0 - 0.14 * line(min(3.5 - slab.x, 3.5 - slab.y), 0.03);
    if (vWorld.y > -0.01) {
      vec3 yellow = vec3(0.82, 0.46, 0.02);
      base = mix(base, yellow, 0.85 * line(vWorld.z + 3.0, 0.09));
      base = mix(base, vec3(0.75), 0.6 * line(vWorld.z - 0.35, 0.05) * step(0.4, fract(vWorld.x / 3.0)));
      // Bay outlines under each project stack.
      vec2 bay = vec2(abs(mod(vWorld.x + 7.0, 14.0) - 7.0), abs(vWorld.z - 8.0));
      if (abs(vWorld.x) < 35.0) {
        vec2 q = bay - vec2(5.75, 1.15);
        float d = max(q.x, q.y);
        base = mix(base, vec3(0.8), 0.75 * line(d, 0.06));
      }
    }
  } else if (material == 3) {
    vec2 p = vWorld.xz;
    float t = uTime;
    float calm = 1.0 / (1.0 + dist * 0.012);
    vec2 wave = vec2(
      cos(p.x * 0.9 + p.y * 0.35 + t * 1.1) + 0.7 * cos(p.x * 2.1 - p.y * 1.3 + t * 1.7),
      cos(p.y * 1.1 + p.x * 0.25 - t * 0.9) + 0.7 * sin(p.y * 2.6 + p.x * 1.1 + t * 1.4));
    wave += (vec2(noise(p * 1.7 + t * 0.5), noise(p * 1.7 - t * 0.4 + 9.0)) - 0.5) * 2.2;
    n = normalize(vec3(wave.x * 0.055 * calm, 1.0, wave.y * 0.055 * calm));
    float fresnel = 0.04 + 0.96 * pow(1.0 - max(dot(n, view), 0.0), 4.0);
    vec3 deep = mix(vec3(0.028, 0.16, 0.185), vec3(0.004, 0.014, 0.026), uNight);
    vec3 sky = mix(vec3(0.42, 0.63, 0.72), vec3(0.018, 0.036, 0.07), uNight);
    float lit = sunlight();
    vec3 c = mix(deep * (0.65 + 0.35 * lit), sky, clamp(fresnel, 0.0, 0.85));
    float glint = pow(max(dot(reflect(-uSunDir, n), view), 0.0), 180.0);
    c += vec3(1.0, 0.93, 0.8) * glint * lit * mix(1.4, 0.35, uNight);
    for (int i = 0; i < 4; i++) {
      vec3 l = normalize(uLamps[i] - vWorld);
      c += vec3(1.0, 0.72, 0.4) * pow(max(dot(reflect(-l, n), view), 0.0), 60.0) * 0.5 * uNight;
    }
    c = mix(c, horizon(), 1.0 - exp(-max(dist - 95.0, 0.0) * 0.006));
    color = vec4(pow(c, vec3(1.0 / 2.2)), 1.0);
    return;
  } else if (material == 5) {
    gloss = 0.2;
    base = mix(vec3(0.3, 0.045, 0.03), vec3(0.02, 0.075, 0.125), smoothstep(-0.52, -0.48, vWorld.y));
    base = mix(base, vec3(0.8), line(vWorld.y + 0.5, 0.05));
    if (vNormal.y > 0.5) base = vec3(0.16, 0.05, 0.035);
  } else if (material == 6) {
    vec2 across = abs(vNormal.x) > 0.5 ? vWorld.zy : vWorld.xy;
    vec2 pane = abs(fract(across * vec2(1.05, 0.72)) - 0.5);
    float window = (1.0 - smoothstep(0.24, 0.27, pane.x)) * (1.0 - smoothstep(0.2, 0.23, pane.y));
    window *= step(abs(vNormal.y), 0.5);
    float on = step(0.45, hash(floor(across * vec2(1.05, 0.72)) + 3.0));
    base = mix(base, vec3(0.04, 0.09, 0.12), window);
    emit += vec3(1.0, 0.7, 0.34) * window * on * uNight * 0.9;
  }

  float sun = max(dot(n, uSunDir), 0.0) * sunlight();
  vec3 sunColor = mix(vec3(2.5, 2.25, 1.9), vec3(0.10, 0.15, 0.26), uNight);
  vec3 skyLight = mix(vec3(0.62, 0.78, 0.92), vec3(0.028, 0.046, 0.085), uNight);
  vec3 bounce = mix(vec3(0.36, 0.34, 0.31), vec3(0.03, 0.03, 0.035), uNight);
  vec3 light = sunColor * sun + mix(bounce, skyLight, n.y * 0.5 + 0.5);
  // Objects darken slightly where they meet the ground.
  if (vWorld.y > 0.0 && material != 2) light *= 0.78 + 0.22 * smoothstep(0.0, 1.4, vWorld.y);

  vec3 halfway = normalize(uSunDir + view);
  vec3 shine = sunColor * pow(max(dot(n, halfway), 0.0), 40.0) * gloss * sun;

  if (uNight > 0.001) {
    for (int i = 0; i < 4; i++) {
      vec3 to = uLamps[i] + vec3(0.0, 0.0, 15.0) - vWorld;
      float d2 = dot(to, to);
      vec3 l = to * inversesqrt(d2);
      light += vec3(1.0, 0.76, 0.46) * max(dot(n, l), 0.0) * 240.0 / (70.0 + d2) * uNight;
    }
  }

  vec3 c = base * light * 0.62 + shine + emit;
  c += base * vKind.z * 0.18;
  c = mix(c, horizon(), 1.0 - exp(-max(dist - 95.0, 0.0) * 0.006));
  c = c * (1.0 + c * 0.12) / (1.0 + c * 0.42);
  color = vec4(pow(c, vec3(1.0 / 2.2)), 1.0);
}
