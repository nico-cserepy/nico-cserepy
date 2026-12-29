An ask is a [step](/step) that reuses a saved answer or sends a question outside a program and waits to record the reply.

1. A principal can set a [rule](/rule) that gives the program [permission](/permission) to ask but never to act on the answer.
2. A [predicate](/predicate) sees only the recorded [state](/state), even when the answer came from outside.
3. The [program](/program) reuses an earlier answer when both requests have the [same](/same) path and the same body.
4. If the program must ask outside, the [sandbox](/sandbox) allows only the [interface](/interface) the host provides.
5. A [statement](/statement) can refer to the answer once it becomes an [event](/event).
6. The term comes from the Old English word ascian for seeking an answer and later came to mean naming a price.

[code](/code)  
```rust
fn ask(world: &World, method: &str, path: &str, body: Value) -> Option<Value> { known(world, path, &body).or_else(|| keep(world, path, &body, &from_str(&(world.door)(method, path, &body.to_string())?).ok()?)) }
```
