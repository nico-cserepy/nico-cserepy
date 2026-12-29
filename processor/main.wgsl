@group(0) @binding(0) var<storage, read> things: array<vec2<u32>>;
@group(0) @binding(1) var<storage, read_write> broken: atomic<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) core: vec3<u32>) {
  if core.x < arrayLength(&things) && !graph(things[core.x].x, things[core.x].y) { atomicAdd(&broken, 1); }
}
