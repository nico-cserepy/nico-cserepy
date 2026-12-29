@group(0) @binding(0) var<storage, read> worlds: array<World>;
@group(0) @binding(1) var<storage, read_write> answers: array<u32>;

@compute @workgroup_size(64)
fn ask(@builtin(global_invocation_id) id: vec3<u32>) {
  if id.x >= arrayLength(&worlds) { return; }
  var world = worlds[id.x];
  let stride = (MANY + 31u) / 32u;
  for (var w = 0u; w < stride; w = w + 1u) {
    var bits = 0u;
    for (var b = 0u; b < 32u && w * 32u + b < MANY; b = b + 1u) {
      if claims_holds(w * 32u + b, &world) {
        bits = bits | (1u << b);
      }
    }
    answers[id.x * stride + w] = bits;
  }
}
