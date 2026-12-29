// graph: what the device does with the block that the encoder made.
// The head of the block says how many objects and links there are and where each column begins.
@group(0) @binding(0) var<storage, read> block: array<u32>;
// One number for each object. The host gives a bit to each object where a walk begins.
@group(0) @binding(1) var<storage, read_write> seen: array<atomic<u32>>;
// Two copies of a column that leads from each commit to an earlier one. A step reads one copy and writes the other.
@group(0) @binding(2) var<storage, read_write> up: array<u32>;
// The first number says whether the last round found anything new.
@group(0) @binding(3) var<storage, read_write> found: array<atomic<u32>>;

const HASH = 4; const KIND = 5; const FIRST = 6; const SOURCE = 7; const GOAL = 8; const NAME = 9; const TEXT = 13;
const NONE = 0xffffffff;
override side: u32 = 0;
fn column(name: u32, row: u32) -> u32 { return block[block[name] + row]; }

fn mark(row: u32, bits: u32) {
  if (bits & ~atomicLoad(&seen[row])) == 0 { return; }
  atomicOr(&seen[row], bits);
  atomicStore(&found[0], 1);
}

// Each link hands the bits of its source to its goal. All links do this at the same time.
@compute @workgroup_size(64) fn spread(@builtin(global_invocation_id) id: vec3<u32>) {
  if id.x >= block[1] { return; }
  let goal = column(GOAL, id.x);
  if goal != NONE { mark(goal, atomicLoad(&seen[column(SOURCE, id.x)])); }
}

// At first each commit leads to its first parent, and everything else leads to itself.
@compute @workgroup_size(64) fn begin(@builtin(global_invocation_id) id: vec3<u32>) {
  if id.x >= block[0] { return; }
  up[id.x] = id.x;
  let parent = column(FIRST, id.x) + 1;
  if column(KIND, id.x) == 1 && parent < column(FIRST, id.x + 1) && column(GOAL, parent) != NONE { up[id.x] = column(GOAL, parent); }
}

// Each step hands the bits on and then doubles the length of every leap, so 20 steps are enough for a million commits in a row.
@compute @workgroup_size(64) fn leap(@builtin(global_invocation_id) id: vec3<u32>) {
  let rows = block[0];
  if id.x >= rows { return; }
  let to = up[id.x + side * rows];
  if to != id.x { mark(to, atomicLoad(&seen[id.x])); }
  up[id.x + (1 - side) * rows] = up[to + side * rows];
}

// Write down what the second walk reached and the first did not. That is what a push has to send, and the decoder takes these rows as they are.
@compute @workgroup_size(64) fn gather(@builtin(global_invocation_id) id: vec3<u32>) {
  if id.x < block[0] && atomicLoad(&seen[id.x]) == 2 { up[atomicAdd(&found[1], 1)] = id.x; }
}
