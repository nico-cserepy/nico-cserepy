[ask](/ask)  
    [Step](/step) that sends a question out of the program and waits for an answer that becomes part of the state

[term](/term)  
    [Act](/act) of calling for an answer in Old English under the name ascian  
    [Act](/act) of naming a price in later English

[state](/state)  
    [Step](/step) after which every statement can use the answer

[predicate](/predicate)  
    [Step](/step) that is not a predicate because the world can change the answer

[permission](/permission)  
    [Step](/step) that a rule of the principal stops if it would delete something or merge a proposal

[same](/same)  
    [Step](/step) that takes the known answer if somebody asked the same before

[sandbox](/sandbox)  
    [Step](/step) that is the only way out of a closed program

[code](/code)  
```rust
fn ask(world: &World, method: &str, path: &str, body: Value) -> Option<Value> { known(world, path, &body).or_else(|| keep(world, path, &body, &from_str(&(world.door)(method, path, &body.to_string())?).ok()?)) }
```
