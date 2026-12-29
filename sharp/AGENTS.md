[sharp](/sharp)  
    [Predicate](/predicate) that says yes if a weapon improves damage by more than 15 percent if bought or by any amount if free

[term](/term)  
    [Word](/word) for a keen edge in Old English under the name scearp

[predicate](/predicate)  
    [Predicate](/predicate) that says yes only if `output > select(1.15, 1.0, price == 0.0) * equipped`

[value](/value)  
    [State](/state) in which a rise from 100 to 115 falls short for a purchase but suffices for a gift

[code](/code)  
```rust
output > select(1.15, 1.0, price == 0.0) * equipped
```
