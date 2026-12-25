#version 300 es
precision highp float;

in vec2 vAt;
uniform sampler2D uPicture;
uniform vec3 uTop, uHaze, uDisc;
uniform vec4 uSunAt;    // position, size, strength of its rays
uniform vec4 uView;     // aspect, horizon height, night, time
uniform vec2 uPart;     // the used share of the picture; 0 while drawing the sky
uniform float uDot, uText;  // uText: where the text ends
uniform float uSide;        // and how far to the right it goes
uniform float uFade;        // on the way through a door
out vec4 color;

float hash(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }

void main() {
  if (uPart.x > 0.0) {
    vec2 at = (vAt * 0.5 + 0.5) * uPart, dot_ = 1.0 / vec2(textureSize(uPicture, 0));
    vec3 scene = textureLod(uPicture, at, 0.0).rgb;
    // The nearest flowers are out of focus, as through a lens.
    float blur = smoothstep(-0.62, -1.0, vAt.y) * step(1.1, uView.x);
    if (blur > 0.0) {
      vec3 sum = scene;
      for (int i = 0; i < 12; i++) {
        float a = float(i) * 2.399963, r = sqrt(float(i) + 0.6) * 2.1 * blur;
        sum += textureLod(uPicture, min(at + vec2(cos(a), sin(a)) * r * dot_, uPart - dot_), blur * 1.2).rgb;
      }
      scene = sum / 13.0;
    }
    // Lamps, screens and the sun spill light. Smaller copies of the picture
    // are the blur; the alpha says what shines.
    vec3 glow = vec3(0.0);
    for (int i = 2; i < 7; i++) {
      float level = float(i);
      vec2 wide = dot_ * exp2(level) * 0.5;
      for (int j = 0; j < 4; j++) {
        vec2 corner = vec2(j & 1, j >> 1) * 2.0 - 1.0;
        vec4 s = textureLod(uPicture, min(at + corner * wide, uPart - dot_), level);
        glow += s.rgb * s.a * 0.25 * (i < 4 ? 0.16 : 0.24);
      }
    }
    scene += glow * mix(0.55, 1.25, uView.z) * (1.0 - scene * 0.55);
    // Colour like film: deeper shade, softer light, richer hues.
    float grey = dot(scene, vec3(0.3, 0.59, 0.11));
    scene = mix(vec3(grey), scene, 1.08);
    scene = mix(scene, scene * scene * (3.0 - 2.0 * scene), 0.3);
    scene *= 1.0 - 0.2 * smoothstep(0.75, 1.55, length(vAt * vec2(0.95, 1.0)));
    scene += (hash(gl_FragCoord.xy * 0.013) - 0.5) * 0.012;
    // Clear air behind the text, beside or above the rickshaw.
    float air = uView.x > 1.1 ? smoothstep(uSide + 0.16, uSide - 0.16, vAt.x) * smoothstep(uText - 0.28, uText + 0.02, vAt.y) : smoothstep(uText - 0.2, uText + 0.02, vAt.y);
    color = vec4(mix(scene, uTop, max(air * 0.9, uFade)), 1.0);
    return;
  }
  vec2 p = mat2(0.819, 0.574, -0.574, 0.819) * gl_FragCoord.xy * 6.2832 / uDot;
  float dots = 0.5 + 0.25 * (cos(p.x) + cos(p.y));
  // Plain colour at the top, where the menu bar and the text are.
  float rise = smoothstep(uView.y, 0.8, vAt.y);
  vec3 c = mix(uHaze, uTop, rise);

  vec2 from = (vAt - uSunAt.xy) * vec2(uView.x, 1.0);
  float r = length(from), size = uSunAt.z;
  float wedge = sin(atan(from.y, from.x) * 14.0 + uView.w * 0.12);
  float ray = smoothstep(-0.5, 0.7, wedge) * smoothstep(2.6, 0.3, r);
  c = mix(c, mix(uHaze, uDisc, 0.35), ray * uSunAt.w * 0.3);
  float halo = 1.0 - smoothstep(size, size * 2.1, r);
  c = mix(c, uDisc, (halo * halo * 0.6 + (dots - 0.5) * 0.12 * halo) * step(0.001, size));
  float disc = 1.0 - smoothstep(size - 0.004, size + 0.004, r);
  c = mix(c, uDisc, disc);

  vec2 grid = vec2(vAt.x * uView.x, vAt.y) * 17.0;
  float seed = hash(floor(grid));
  vec2 at = fract(grid) - 0.5 - (vec2(fract(seed * 19.0), fract(seed * 71.0)) - 0.5) * 0.7;
  float twinkle = 0.65 + 0.35 * sin(uView.w * 1.5 + seed * 40.0);
  float star = (1.0 - smoothstep(0.03, 0.06, length(at))) * step(0.72, seed) * twinkle;
  c = mix(c, vec3(1.0, 0.86, 0.72), star * uView.z * smoothstep(0.1, 0.6, rise));
  color = vec4(c, max(disc * 0.55, star * uView.z));
}
