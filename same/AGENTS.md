Same is a [predicate](/predicate) that says yes when the hashes of two rows of bytes agree.  
The program skips the [commit](/commit) when the proposed tree and the last recorded tree have no [diff](/diff).  
A [program](/program) can compare the stored [hash](/hash) of each row without reading the bytes again.  
The term comes from the Old Norse word samr.  
For a whole [tree](/tree) the program can compare its root hash with the root hash of another tree in one [step](/step).

[code](/code)  
```rust
fn same(world: &World, word: &str) -> Option<String> { below(world, word).filter(|commit| tree(world, word) == root(world, commit)) }
```
