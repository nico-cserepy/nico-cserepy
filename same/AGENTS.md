[Predicate](/predicate) that says yes about two things with equal hashes.  
[Predicate](/predicate) that stops a new [commit](/commit) if it would change nothing.  
[hash](/hash): [Predicate](/predicate) that compares two numbers and reads neither of the two contents.  
term: Word from Old Norse under the name samr.  
[tree](/tree): [Predicate](/predicate) that compares two whole trees in one step.

[code](/code)  
```rust
fn same(world: &World, word: &str) -> Option<String> { below(world, word).filter(|commit| tree(world, word) == root(world, commit)) }
```
