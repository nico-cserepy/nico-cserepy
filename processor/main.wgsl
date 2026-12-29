@group(0) @binding(0) var<storage, read> things: array<u32>;
@group(0) @binding(1) var<storage, read_write> broken: atomic<u32>;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) core: vec3<u32>) {
  let count = arrayLength(&things) / WORDS;
  if core.x >= count { return; }
  var bits: array<u32, WORDS>;
  for (var i = 0u; i < WORDS; i = i + 1u) {
    bits[i] = things[core.x * WORDS + i];
  }
  if !graph(bits) { atomicAdd(&broken, 1u); }
}
