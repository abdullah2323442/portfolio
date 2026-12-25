#version 300 es
precision highp float;

uniform sampler2D uImage;
uniform float uShown, uEdge;
uniform vec2 uHome;  // 1 where the photo may show: above, below
in vec2 vAt;
out vec4 color;

void main() {
  float here = gl_FragCoord.y < uEdge ? uHome.y : uHome.x;
  // It develops and dissolves in fine grain, together with the dots.
  float grain = fract(sin(dot(floor(gl_FragCoord.xy / 2.0), vec2(12.9898, 78.233))) * 43758.5453);
  float shown = smoothstep(grain * 0.5, grain * 0.5 + 0.5, uShown);
  float fade = smoothstep(-1.45, -0.95, (vAt.y - 0.5) * 3.0);
  color = texture(uImage, vec2(vAt.x, 1.0 - vAt.y)) * shown * fade * here;
}
