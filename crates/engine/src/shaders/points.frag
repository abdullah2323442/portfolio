#version 300 es
precision mediump float;

// Two palettes at once: the section above the edge and the one below it.
uniform vec3 uLowA, uHighA, uHotA, uLowB, uHighB, uHotB;
uniform float uGlowA, uGlowB;
uniform vec2 uHome;  // 1 where the photo may show: above, below
uniform highp float uEdge;

in vec2 vLook;
in float vAlpha;
in float vCovered;
out vec4 color;

void main() {
  float d = length(gl_PointCoord - 0.5) * 2.0;
  bool below = gl_FragCoord.y < uEdge;
  float a = smoothstep(1.0, 0.5, d) * vAlpha * (1.0 - vCovered * (below ? uHome.y : uHome.x));
  vec3 low = below ? uLowB : uLowA, high = below ? uHighB : uHighA, hot = below ? uHotB : uHotA;
  float glow = below ? uGlowB : uGlowA;
  vec3 c = mix(mix(low, high, vLook.x), hot, vLook.y);
  // Premultiplied: with a lower alpha the particle adds light instead of covering.
  color = vec4(c * a, a * mix(1.0, 0.35, glow));
}
