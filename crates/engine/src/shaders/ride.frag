#version 300 es
precision highp float;

in vec3 vWorld, vNormal;
in vec4 vPaint;

uniform vec3 uEye, uSun, uLight, uShade, uHaze, uGrass, uPath, uWater;
uniform vec4 uCar, uPond;
uniform vec4 uFloor;  // the plain floor of a stage, instead of the meadow
uniform float uTime, uNight, uDot;
uniform highp int uMode;
uniform sampler2D uLogo;
out vec4 color;

// Shading is printed: a screen of dots that grow where the light falls.
float screen() {
  vec2 p = mat2(0.819, 0.574, -0.574, 0.819) * gl_FragCoord.xy * 6.2832 / uDot;
  return 0.5 + 0.25 * (cos(p.x) + cos(p.y));
}

float hash(vec2 p) {
  p = fract(p * vec2(0.1031, 0.1131));
  p += dot(p, p.yx + 33.33);
  return fract((p.x + p.y) * p.x * 7.13);
}

float line(float d, float half_, float w) { return 1.0 - smoothstep(half_ - w, half_ + w, abs(d)); }

float road(float z) { return 5.0 * sin(z * 0.045) + 2.2 * sin(z * 0.11 + 1.0); }  // must match ride.rs

vec3 ground(vec2 p, float dots) {
  float side = p.x - road(p.y), s = -p.y;
  float w = fwidth(side) * 0.75 + 0.002, ws = fwidth(s) * 0.75 + 0.002;
  float distant = smoothstep(0.35, 0.05, max(w, ws));

  float patches = 0.5 + 0.3 * sin(p.x * 0.31 + 1.3 * sin(p.y * 0.17)) + 0.2 * sin(p.y * 0.47 + p.x * 0.2);
  vec3 c = uGrass * mix(0.84, 1.06, smoothstep(dots - 0.1, dots + 0.1, patches));
  // Small printed blossoms fill the gaps between the real ones.
  vec2 cell = floor(p / 0.62), at = fract(p / 0.62) - 0.5;
  float seed = hash(cell);
  vec2 shift = vec2(fract(seed * 17.0), fract(seed * 53.0)) * 0.6 - 0.3;
  float bloom = (1.0 - smoothstep(0.07, 0.07 + w * 2.0, length(at - shift))) * step(0.62, seed) * distant;
  vec3 petal = seed > 0.9 ? vec3(1.0, 0.42, 0.55) : seed > 0.76 ? vec3(1.0, 0.8, 0.25) : vec3(1.0, 0.95, 0.88);
  c = mix(c, petal, bloom);

  // The pond, with rings that travel outwards.
  float shore = length((p - uPond.xy) / uPond.zw);
  float ws2 = fwidth(shore);
  float ripple = line(fract(shore * 5.0 - uTime * 0.12) - 0.5, 0.035, ws2 * 5.0) * smoothstep(1.0, 0.5, shore);
  vec3 water = mix(uWater, vec3(1.0), 0.55 * ripple);
  c = mix(c, vec3(0.95, 0.86, 0.62), 1.0 - smoothstep(1.07 - ws2, 1.07 + ws2, shore));
  c = mix(c, water, 1.0 - smoothstep(1.0 - ws2, 1.0 + ws2, shore));

  float kerb = abs(fract(s / 1.7) - 0.5) < 0.25 ? 1.0 : 0.0;
  vec3 edge = mix(vec3(0.93, 0.2, 0.28), vec3(1.0, 0.94, 0.85), mix(0.5, kerb, distant));
  c = mix(c, edge, line(side, 2.42, w));
  c = mix(c, uPath, line(side, 2.2, w));
  float dash = line(fract(s / 3.2) - 0.5, 0.24, ws / 3.2);
  c = mix(c, vec3(1.0, 0.9, 0.7), line(side, 0.07, w) * dash);
  return c;
}

// What a polished surface sees: the ground, the horizon, the open sky and
// one long soft lamp, as in a photo studio.
vec3 mirror(vec3 r) {
  vec3 sky = mix(uHaze, mix(uHaze, vec3(1.0), 0.55) * uLight, smoothstep(0.0, 0.7, r.y));
  vec3 c = mix(uPath * 0.55, sky, smoothstep(-0.08, 0.06, r.y));
  return c + uLight * 0.55 * smoothstep(0.38, 0.48, r.y) * smoothstep(0.74, 0.62, r.y);
}

void main() {
  if (uMode == 4) {
    // A logo keeps its own colours. The paint says which part of which one.
    // The left half is one logo, the right half has three, one above the other.
    vec2 at = vPaint.b < 0.25 ? vec2(vPaint.r * 0.5, vPaint.g) : vec2(0.5 + vPaint.r * 0.5, (vPaint.g + floor((1.0 - vPaint.b) * 4.0 + 0.5)) / 3.0);
    vec4 logo = texture(uLogo, at);
    vec3 c = (1.0 - logo.a) * vec3(0.97) + logo.rgb;
    color = vec4(mix(c, uHaze, smoothstep(26.0, 118.0, length(vWorld - uEye)) * 0.92), 0.0);
    return;
  }
  if (uMode == 5) {
    // Something drawn on the page's own canvas: an app, a letter, a sign.
    color = vec4(texture(uLogo, vPaint.rg * 0.99609375).rgb, 0.0);
    return;
  }
  float dots = screen();
  vec2 from = vWorld.xz - uCar.xy;
  float along = dot(from, uCar.zw), across = length(from - along * uCar.zw);
  float beam = uNight * smoothstep(1.0, 0.25, across / (0.45 + along * 0.34)) * step(0.9, along) * exp(-along * 0.09) * 1.5;

  vec3 eye = normalize(uEye - vWorld);
  float away = length(vWorld - uEye);
  bool earth = uMode == 1 || uMode == 2;
  bool person = !earth && abs(vPaint.a - 0.25) < 0.05, gloss = !earth && abs(vPaint.a - 0.75) < 0.05;
  bool stage = uFloor.a > 0.5;
  vec3 paint = !earth ? vPaint.rgb : stage ? uFloor.rgb : ground(vWorld.xz, dots);
  vec3 n = earth ? vec3(0.0, 1.0, 0.0) : normalize(gl_FrontFacing ? vNormal : -vNormal);
  float facing = max(dot(n, eye), 0.0), glow = 0.0;

  // Sun, open sky from above, and colour thrown back by the meadow.
  float sun = smoothstep(-0.25, 0.95, dot(n, uSun));
  if (uMode == 2) sun = 0.0;
  if (person) sun = smoothstep(0.1, 0.98, 0.5 + 0.36 * dot(n, uSun) + 0.3 * dot(n, normalize(eye + vec3(0.0, 0.7, 0.0))));
  // The print survives as a fine grain where light turns into shade.
  float grain = person ? 0.05 : 0.2;
  sun = clamp(sun + (dots - 0.5) * grain * 4.0 * sun * (1.0 - sun) + (earth ? 0.0 : (dots - 0.5) * 0.04), 0.0, 1.0);
  vec3 shade = person ? mix(uShade, vec3(0.5), 0.3) : uShade;
  vec3 light = person ? max(uLight, vec3(0.86)) : uLight;
  vec3 c = paint * mix(shade, light * 1.04, sun);
  if (!earth) {
    c += paint * uGrass * 0.22 * max(-n.y * 0.6 + 0.4, 0.0) * (1.0 - uNight * 0.7);
    // Little light reaches the foot of things.
    c *= mix(0.72, 1.0, smoothstep(-0.05, 0.55, vWorld.y));
    // A thin edge of sky around every form.
    c += (paint * 0.5 + 0.06) * mix(uHaze, uLight, 0.5) * pow(1.0 - facing, 3.0) * (person ? 0.9 : 0.42) * max(n.y * 0.6 + 0.5, 0.0);
  }
  vec3 middle = normalize(eye + uSun);
  if (person) c += 0.13 * uLight * pow(max(dot(n, middle), 0.0), 26.0);
  if (gloss) {
    float coat = 0.07 + 0.6 * pow(1.0 - facing, 4.0);
    c = mix(c, mirror(reflect(-eye, n)), coat) + mirror(reflect(-eye, n)) * 0.05;
    float spark = pow(max(dot(n, middle), 0.0), 140.0);
    c += uLight * spark * 0.9;
    glow = spark * 0.5;
  }
  // A stage is a pool of light in the colour of its project.
  if (earth && stage) c = mix(c, uHaze, smoothstep(1.6, 6.5, length(vWorld.xz - uCar.xy)));
  if (earth && !stage) {
    float side = abs(vWorld.x - road(vWorld.z)), low = pow(1.0 - facing, 4.0);
    // The road shines a little towards the horizon.
    c = mix(c, uHaze, step(side, 2.2) * low * 0.42 * (uMode == 2 ? 0.4 : 1.0));
    vec2 q = (vWorld.xz - uPond.xy) / uPond.zw;
    float wet = smoothstep(1.0, 0.97, length(q));
    if (wet > 0.0) {
      vec2 w = vec2(sin(vWorld.x * 3.1 + uTime * 1.1) + sin(vWorld.z * 4.7 - uTime * 1.4), sin(vWorld.z * 3.7 + uTime) + sin(vWorld.x * 5.3 + uTime * 1.2));
      vec3 wave = normalize(vec3(w.x * 0.035, 1.0, w.y * 0.035));
      float spark = pow(max(dot(wave, middle), 0.0), 420.0);
      c = mix(c, mirror(reflect(-eye, wave)), wet * (0.16 + 0.6 * low)) + uLight * spark * wet;
      glow = spark * wet * 0.6;
    }
  }
  c += paint * vec3(1.0, 0.8, 0.46) * beam * (earth ? 0.9 : 0.45 + 0.55 * max(dot(n, eye), 0.0));
  if (!earth && vPaint.a > 0.9) {
    c = vPaint.rgb;
    glow = 1.0;
  }

  // Air between here and there: warmer towards the sun.
  float air = smoothstep(26.0, 118.0, away) * 0.92;
  vec3 mist = mix(uHaze, uHaze * 0.7 + uLight * 0.3, 0.6 * pow(max(dot(-eye, normalize(vec3(uSun.x, 0.1, -abs(uSun.z)))), 0.0), 5.0) * (1.0 - uNight));
  color = vec4(mix(c, mist, air), glow * (1.0 - air));
}
