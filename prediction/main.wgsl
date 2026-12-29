struct Entry { hi: u32, lo: u32, v: f32, pad: u32 }
@group(0) @binding(0) var<storage, read> e: array<Entry>;
@group(0) @binding(1) var<storage, read> at: array<u32>;
@group(0) @binding(2) var<storage, read_write> out: array<f32>;

fn less(a: Entry, b: Entry) -> bool {
  return a.hi < b.hi || (a.hi == b.hi && a.lo < b.lo);
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
  let n = arrayLength(&at) - 1u;
  if id.x >= n || id.y >= n { return; }
  var s = 0.0;
  for (var i = at[id.x]; i < at[id.x + 1u]; i = i + 1u) {
    let k = e[i];
    var l = at[id.y];
    var h = at[id.y + 1u];
    while l < h {
      let m = l + (h - l) / 2u;
      if less(e[m], k) { l = m + 1u; } else { h = m; }
    }
    if l < at[id.y + 1u] && e[l].hi == k.hi && e[l].lo == k.lo {
      s = fma(k.v, e[l].v, s);
    }
  }
  out[id.y * n + id.x] = s;
}
