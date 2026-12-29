[Row](/row) of bytes that a store keeps as it is without a name.

1. [Row](/row) whose [hash](/hash) `blob` calculates from its length and its content.
2. [Row](/row) whose [name](/name) stands outside it in a tree.
3. [statement](/statement): [Statement](/statement) that the dictionary keeps in a blob of its own.
4. term: [Thing](/thing) without a clear shape in English.
5. term: [Row](/row) of bytes that a program keeps as one whole.

[code](/code)  
```rust
fn blob(text: &str) -> String { hash(&format!("blob {}\0{text}", text.len())) }
```
