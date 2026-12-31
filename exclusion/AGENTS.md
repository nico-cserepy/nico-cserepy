↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [symbol](/symbol)  
↑ [instruction](/instruction)  
**exclusion**  
↓ Latin claudere

An exclusion is an [instruction](/instruction) that sets a bit to one only if the two integers differ at that place.

1. [latin](/latin): Claudere meant to shut, and excludere meant to shut out, as here the case of two ones is shut out.
2. A second [step](/step) with the same [integer](/integer) gives the first one back, so an exclusion undoes itself.
3. Nearly every [language](/language) gives it the [name](/name) xor, which is short for exclusive or.

[code](/code)  
```rust
atom! {
    facet: (a: u32, b: u32) -> u32,
    rust: a ^ b,
    wasm: i32.xor,
    wgsl: a ^ b,
    case: 12, 10 => 6,
}
```
