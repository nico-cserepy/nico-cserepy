↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [symbol](/symbol)  
↑ [instruction](/instruction)  
**addition**  
↓ Latin dere

An addition is an [instruction](/instruction) that makes one integer from two by counting on from the first as far as the second says.

1. [latin](/latin): Dere meant to put, and addere meant to put to something.
2. Each of the 32 places holds one [bit](/bit), so the [limit](/limit) is 4294967295, and after it the count starts again at zero.
3. The [language](/language) Rust can stop a [program](/program) there instead, so the code asks for the addition that starts again.

[code](/code)  
```rust
atom! {
    facet: (a: u32, b: u32) -> u32,
    rust: a.wrapping_add(b),
    wasm: i32.add,
    wgsl: a + b,
    case: 4294967295, 1 => 0,
}
```

Where others use the word:

1. [doc.rust-lang.org/std/primitive.u32.html](https://doc.rust-lang.org/std/primitive.u32.html) says “Wrapping (modular) addition. Computes self + rhs, wrapping around at the boundary of the type”. Rust has several additions, and this one starts again at zero. The plain plus does the same only if the program was built without checks.
2. [www.w3.org/TR/WGSL/](https://www.w3.org/TR/WGSL/) says “Addition. Component-wise when T is a vector”. T is the type of the two numbers, and a vector is a short row of them. For integers another line of the spec says that too large a sum is taken modulo the number of patterns, so it starts again at zero as well.
