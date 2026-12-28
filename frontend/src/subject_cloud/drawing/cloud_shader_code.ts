export const vertexShaderCode = `#version 300 es
void main() {
  vec2 corner = vec2(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0);
  gl_Position = vec4(corner, 0.0, 1.0);
}`

export const fragmentShaderCode = `#version 300 es
precision highp float;
precision highp sampler2D;

uniform sampler2D grid;
uniform float cellSize;
uniform float height;
uniform vec2 worldCorner;
uniform float zoom;
out vec4 color;

vec4 calculateWeights(float share) {
  float rest = 1.0 - share;
  return vec4(
    rest * rest * rest,
    3.0 * share * share * share - 6.0 * share * share + 4.0,
    3.0 * rest * rest * rest - 6.0 * rest * rest + 4.0,
    share * share * share
  ) / 6.0;
}

vec4 sampleGrid(vec2 position) {
  vec2 base = floor(position);
  vec4 horizontal = calculateWeights(position.x - base.x);
  vec4 vertical = calculateWeights(position.y - base.y);
  ivec2 lastCell = textureSize(grid, 0) - 1;
  vec4 sum = vec4(0.0);
  for (int row = 0; row < 4; row++) {
    for (int column = 0; column < 4; column++) {
      ivec2 cell = clamp(ivec2(base) + ivec2(column - 1, row - 1), ivec2(0), lastCell);
      sum += horizontal[column] * vertical[row] * texelFetch(grid, cell, 0);
    }
  }
  return sum;
}

float createSpot(vec2 position) {
  position = fract(position * vec2(0.1031, 0.1030));
  position += dot(position, position.yx + 33.33);
  return fract((position.x + position.y) * position.x);
}

float createNoise(vec2 position) {
  vec2 base = floor(position);
  vec2 share = fract(position);
  share = share * share * share * (share * (share * 6.0 - 15.0) + 10.0);
  return mix(
    mix(createSpot(base), createSpot(base + vec2(1.0, 0.0)), share.x),
    mix(createSpot(base + vec2(0.0, 1.0)), createSpot(base + 1.0), share.x),
    share.y
  );
}

float layerNoise(vec2 position) {
  float sum = 0.0;
  float strength = 0.5;
  for (int layer = 0; layer < 5; layer++) {
    sum += strength * createNoise(position);
    position = mat2(1.6, 1.2, -1.2, 1.6) * position + 17.0;
    strength *= 0.5;
  }
  return sum;
}

vec3 addTexture(vec3 oklab, float density, vec2 place) {
  vec2 drift = vec2(layerNoise(place / 150.0 + 4.0), layerNoise(place / 150.0 + 31.0));
  float cloth = layerNoise(place / 105.0 + drift * 2.6) - 0.48;
  float thickness = smoothstep(0.35, 1.9, density) - 0.45;
  float turn = (drift.x - 0.48) * 0.55;
  mat2 rotation = mat2(cos(turn), sin(turn), -sin(turn), cos(turn));
  return vec3(
    oklab.x + cloth * 0.2 + thickness * 0.045,
    rotation * oklab.yz * (1.0 + cloth * 0.35)
  );
}

float encodeChannel(float light) {
  return light <= 0.0031308 ? 12.92 * light : 1.055 * pow(light, 1.0 / 2.4) - 0.055;
}

vec3 convertToRgb(vec3 oklab) {
  float longCone = pow(max(0.0, oklab.x + 0.3963377774 * oklab.y + 0.2158037573 * oklab.z), 3.0);
  float mediumCone = pow(max(0.0, oklab.x - 0.1055613458 * oklab.y - 0.0638541728 * oklab.z), 3.0);
  float shortCone = pow(max(0.0, oklab.x - 0.0894841775 * oklab.y - 1.291485548 * oklab.z), 3.0);
  vec3 light = clamp(vec3(
    4.0767416621 * longCone - 3.3077115913 * mediumCone + 0.2309699292 * shortCone,
    -1.2684380046 * longCone + 2.6097574011 * mediumCone - 0.3413193965 * shortCone,
    -0.0041960863 * longCone - 0.7034186147 * mediumCone + 1.707614701 * shortCone
  ), 0.0, 1.0);
  return vec3(encodeChannel(light.r), encodeChannel(light.g), encodeChannel(light.b));
}

void main() {
  vec2 pixel = vec2(gl_FragCoord.x, height - gl_FragCoord.y);
  vec4 cell = sampleGrid(pixel / cellSize - 0.5);
  if (cell.x < 0.03) {
    color = vec4(0.0);
    return;
  }
  vec3 oklab = addTexture(cell.yzw / cell.x, cell.x, pixel / zoom + worldCorner);
  float opacity = smoothstep(0.1, 0.72, cell.x);
  float dither = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  color = vec4((convertToRgb(oklab) + (dither - 0.5) / 255.0) * opacity, opacity);
}`
