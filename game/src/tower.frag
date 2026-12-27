in vec3 world;
in vec2 spot;
flat in int surface, picture;
uniform highp sampler2DArray pictures;
out vec4 color;

const float POWER = 32., FALL = 2.3, NEAR = 3., BOUNCE = .008; // the light
const float PRESS = 1.1, WHITE = .14, TOE = .06; // the film: how it takes bright, very bright and dark places

void main() {
  // the only light is just behind the eyes
  vec3 to_light = eye - forward * .3 - world;
  float far = length(to_light);
  vec3 normal = cross(dFdx(world), dFdy(world));
  // the triangles are flat, but the underside of the stairs is one curved slope
  if (surface == UNDERSIDE) normal = vec3(vec2(world.y, -world.x) * LAP_HEIGHT / TAU / dot(world.xy, world.xy), 1);
  float facing = abs(dot(normalize(normal), to_light / far));

  // the front edge of a step is pale
  float blur = fwidth(spot.y);
  vec3 wood = mix(vec3(.62, .47, .30), vec3(.34, .255, .165), smoothstep(.05 - blur, .05 + blur, spot.y));
  vec3 paint = surface == STEP ? wood
    : surface == UNDERSIDE ? vec3(.26, .195, .13)
    : surface == FRONT ? vec3(.42, .315, .20)
    : surface == RAIL ? vec3(.23, .125, .065)
    : vec3(.10, .085, .075);

  vec2 pixel = spot * PICTURE, across = dFdx(pixel), down = dFdy(pixel), size = abs(across) + abs(down);
  float aim = 0., rim = 0.;
  if (surface < STEP) {
    // books are square pixels with smooth edges
    vec2 seam = floor(pixel + .5), at = seam + clamp((pixel - seam) / min(size, 1.), -.5, .5);
    paint = textureGrad(pictures, vec3(at / PICTURE, picture), across / PICTURE, down / PICTURE).rgb;
    if (picture == aimed) {
      vec2 past = max(edges.xy - pixel, pixel - edges.zw) / size;
      float edge = max(past.x, past.y), outside = smoothstep(-.5, .5, edge);
      aim = 1. - outside;
      rim = outside * (1. - smoothstep(1.8, 2.8, edge));
    }
  }

  float light = POWER * (facing / (pow(far, FALL) + NEAR) + BOUNCE / (1. + far * far * .12));
  light = mix(light, max(light * 1.5, .9), aim);
  vec3 c = paint * vec3(light, pow(light, 1.08) * .73, pow(light, 1.2) * .44);

  float top = max(c.r, max(c.g, c.b)) + 1e-5;
  c *= top / (top + TOE);
  top = top * top / (top + TOE) + 1e-5;
  c = mix(c / (1. + top * PRESS), c / (1. + c * PRESS), WHITE);
  c = mix(pow(c, vec3(1. / 2.2)), vec3(1., .94, .80), rim);

  // a little noise hides stripes in the dark
  float noise = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(.06711056, .00583715))));
  color = vec4(c + (noise - .5) / 255., 1);
}
