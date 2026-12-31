↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [symbol](/symbol)  
↑ [instruction](/instruction)  
**disjunction**  
↓ Latin iungere

A disjunction is an [instruction](/instruction) that sets a bit to one if at least one of the two integers has a one at that place.

1. [latin](/latin): Iungere meant to join, and disiungere meant to separate, so it names two sides that can stand alone.
2. Change every [bit](/bit) of both integers and of the result into its opposite, and it becomes a [conjunction](/conjunction).
3. Nearly every [language](/language) gives it the [name](/name) or.

[code](/code)  
```rust
atom! {
    facet: (a: u32, b: u32) -> u32,
    rust: a | b,
    wasm: i32.or,
    wgsl: a | b,
    case: 12, 10 => 14,
}
```

Where others use the word:

1. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “Return the bitwise disjunction of i1 and i2”. The authors of WebAssembly use our word here too. In daily speech or can mean one of the two but not both. Here both is allowed.
