#version 300 es
precision highp float;
in vec2 vAt;
uniform vec3 uRight;
uniform vec3 uUp;
uniform vec3 uForward;
uniform vec2 uTan;
uniform vec2 uShift;
uniform vec3 uSunDir;
uniform float uNight;
out vec4 color;
float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x),
             mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
void main() {
  vec2 s = (vAt - uShift) * uTan;
  vec3 d = normalize(uForward + uRight * s.x + uUp * s.y);
  float h = max(d.y, 0.0);
  vec3 low = mix(vec3(0.63, 0.77, 0.82), vec3(0.014, 0.034, 0.066), uNight);
  vec3 high = mix(vec3(0.27, 0.52, 0.68), vec3(0.005, 0.012, 0.032), uNight);
  vec3 c = mix(low, high, 1.0 - exp(-h * 3.2));
  // Long, flat cloud bands, as over the Bay of Bengal in winter.
  vec2 q = d.xz / (h + 0.16);
  float cloud = noise(q * vec2(0.55, 1.6)) * 0.6 + noise(q * vec2(1.3, 3.9)) * 0.28 + noise(q * vec2(3.1, 8.0)) * 0.12;
  cloud = smoothstep(0.52, 0.86, cloud) * smoothstep(0.015, 0.14, h);
  c = mix(c, mix(vec3(0.88, 0.92, 0.92), vec3(0.03, 0.045, 0.075), uNight), cloud * 0.6);
  // Hills on the far bank of the Karnaphuli.
  float a = atan(d.x, -d.z);
  float hill = 0.010 + 0.026 * noise(vec2(a * 5.0, 1.0)) + 0.009 * noise(vec2(a * 17.0, 4.0));
  float w = fwidth(d.y);
  float land = 1.0 - smoothstep(hill - w, hill + w, d.y);
  c = mix(c, mix(vec3(0.36, 0.53, 0.56), vec3(0.010, 0.022, 0.04), uNight), land * 0.8);
  if (uNight > 0.01 && land < 0.5) {
    vec2 g = vec2(a, asin(d.y)) * 170.0;
    float star = step(0.992, hash(floor(g))) * smoothstep(0.2, 0.0, length(fract(g) - 0.5));
    c += star * 0.55 * uNight * (1.0 - cloud) * smoothstep(0.03, 0.2, h);
  }
  color = vec4(pow(c, vec3(1.0 / 2.2)), 1.0);
}
