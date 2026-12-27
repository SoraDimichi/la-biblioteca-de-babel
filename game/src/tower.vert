layout(location = 0) in vec3 place;
layout(location = 1) in vec3 look; // spot on the surface, and the surface
out vec3 world;
out vec2 spot;
flat out int surface, picture;

void main() {
  // near floors first: 0, -1, 1, -2, 2 and so on
  int away = (gl_InstanceID + 1) / 2, story = (gl_InstanceID & 1) == 1 ? -away : away;
  world = place + vec3(0, 0, float(story) * floor_height);
  spot = look.xy;
  surface = int(look.z);
  picture = (base + story + FLOORS) % FLOORS * WALLS + surface;
  vec3 ray = world - eye;
  float depth = dot(ray, forward);
  gl_Position = vec4(vec2(dot(ray, right), dot(ray, up)) * lens, 1.0005 * depth - .1, depth);
}
