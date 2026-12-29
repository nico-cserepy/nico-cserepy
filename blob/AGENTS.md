[Row](/row) of bytes that a store keeps as it is without a name.  
[Row](/row) whose [hash](/hash) `blob` calculates from its length and its content.  
[Row](/row) whose [name](/name) stands outside it in a tree.  
[statement](/statement): [Statement](/statement) that the dictionary keeps in a blob of its own.  
term: [Thing](/thing) without a clear shape in English.  
term: [Row](/row) of bytes that a program keeps as one whole.

[code](/code)  
```rust
fn blob(text: &str) -> String { hash(&format!("blob {}\0{text}", text.len())) }
```
