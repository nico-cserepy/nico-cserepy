[Step](/step) that sends a question out of the program and waits for an answer that becomes part of the state.  
[permission](/permission): [Step](/step) that a rule of the principal stops if it would delete something or merge a proposal.  
[Step](/step) that is not a [predicate](/predicate) because the world can change the answer.  
[Step](/step) that takes the known answer if somebody asked the [same](/same) before.  
[sandbox](/sandbox): [Step](/step) that is the only way out of a closed program.  
[state](/state): [Step](/step) after which every statement can use the answer.  
term: [Act](/act) of calling for an answer in Old English under the name ascian.  
term: [Act](/act) of naming a price in later English.

[code](/code)  
```rust
fn ask(world: &World, method: &str, path: &str, body: Value) -> Option<Value> { known(world, path, &body).or_else(|| keep(world, path, &body, &from_str(&(world.door)(method, path, &body.to_string())?).ok()?)) }
```
