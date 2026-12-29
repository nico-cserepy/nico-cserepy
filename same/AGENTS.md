[same](/same)  
    [Predicate](/predicate) that says yes about two things with [equal](/equal) hashes

[term](/term)  
    [Word](/word) from Old Norse under the name samr

[hash](/hash)  
    [Predicate](/predicate) that compares two numbers and reads neither of the two contents

[commit](/commit)  
    [Predicate](/predicate) that stops a new commit if it would change nothing

[tree](/tree)  
    [Predicate](/predicate) that compares two whole trees in one step

[code](/code)  
```rust
fn same(world: &World, word: &str) -> Option<String> { below(world, word).filter(|commit| tree(world, word) == root(world, commit)) }
```
