↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [statement](/statement)  
↑ [predicate](/predicate)  
**same**  
↓ Indo-European [sem](/sem) “one or together”

Same is a [predicate](/predicate) that says yes when the hashes of two rows of bytes agree.

1. [indoeuropean](/indoeuropean): [Sem](/sem) meant one or together, and the Old Norse samr meant alike.
2. A [program](/program) can compare the stored [hash](/hash) of each row without reading the bytes again.
3. For a whole [tree](/tree) the program can compare its root hash with the root hash of another tree in one [step](/step).
4. The program skips the [commit](/commit) when the proposed tree and the last recorded tree have no [diff](/diff).

[code](/code)  
```rust
fn same(world: &World, word: &str) -> Option<String> { below(world, word).filter(|commit| tree(world, word) == root(world, commit)) }
```
