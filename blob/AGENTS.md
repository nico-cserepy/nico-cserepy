[blob](/blob)  
    [Row](/row) of bytes that a store keeps as it is without a name

[term](/term)  
    [Thing](/thing) without a clear shape in English  
    [Row](/row) of bytes that a program keeps as one whole

[name](/name)  
    [Row](/row) whose name stands outside it in a tree

[statement](/statement)  
    [Statement](/statement) that the dictionary keeps in a blob of its own

[hash](/hash)  
    [Row](/row) whose hash `blob` calculates from its length and its content

[code](/code)  
```rust
fn blob(text: &str) -> String { hash(&format!("blob {}\0{text}", text.len())) }
```
