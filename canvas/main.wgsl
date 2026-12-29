// canvas: draws the graph straight from the columns that the encoder made. No value goes back to the host.
@group(0) @binding(0) var<storage, read> block: array<u32>;
struct View { wide: f32, high: f32, begin: f32, end: f32, published: f32, chosen: f32 }
@group(0) @binding(1) var<uniform> view: View;

const KIND = 5; const SOURCE = 7; const GOAL = 8; const NONE = 0xffffffff;
fn column(name: u32, row: u32) -> u32 { return block[block[name] + row]; }
struct Point { @builtin(position) at: vec4<f32>, @location(0) color: vec4<f32>, @location(1) spot: vec2<f32> }

// The place says when a thing arrived. Commits lie at the top, trees in the middle and contents at the bottom.
fn place(row: u32) -> vec2<f32> {
  let x = (f32(row) - view.begin) / max(view.end - view.begin, 1.0) * 1.94 - 0.97;
  let kind = column(KIND, row);
  let spread = f32((row * 2654435761u) >> 16) / 65535.0;
  let y = select(select(-0.35 - 0.55 * spread, 0.25 - 0.45 * spread, kind == 2), 0.72 + 0.12 * spread, kind == 1);
  return vec2(x, y);
}
fn color(row: u32) -> vec3<f32> {
  let kind = column(KIND, row);
  let base = select(select(vec3(0.16, 0.47, 0.84), vec3(0.11, 0.62, 0.46), kind == 2), vec3(0.92, 0.41, 0.2), kind == 1);
  return select(base, mix(base, vec3(0.6), 0.65), f32(row) < view.published);
}

@vertex fn thing(@builtin(vertex_index) corner: u32, @builtin(instance_index) row: u32) -> Point {
  let side = vec2(f32(corner & 1) * 2 - 1, f32(corner >> 1) * 2 - 1);
  let kind = column(KIND, row);
  let size = select(1.6, 3.2, kind == 1) + select(0.0, 6.0, f32(row) == view.chosen);
  return Point(vec4(place(row) + side * size * 2 / vec2(view.wide, view.high), 0, 1), vec4(color(row), 1), side);
}
@fragment fn dot(point: Point) -> @location(0) vec4<f32> {
  if length(point.spot) > 1 { discard; }
  return point.color;
}

// A line for each link. If one thing is chosen, only its own links stay.
@vertex fn line(@builtin(vertex_index) end: u32, @builtin(instance_index) link: u32) -> Point {
  let source = column(SOURCE, link); let goal = column(GOAL, link);
  let mine = view.chosen < 0 || f32(source) == view.chosen || f32(goal) == view.chosen;
  if goal == NONE || !mine { return Point(vec4(2, 2, 2, 1), vec4(0), vec2(0)); }
  let strength = select(0.7, 0.012, view.chosen < 0);
  return Point(vec4(place(select(source, goal, end == 1)), 0, 1), vec4(color(source) * strength, strength), vec2(0));
}
@fragment fn thread(point: Point) -> @location(0) vec4<f32> { return point.color; }
