↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [symbol](/symbol)  
↑ [instruction](/instruction)  
**shift**  
↓ English sciftan

A shift is an [instruction](/instruction) that moves every bit of an integer by the same number of places, so some fall out.

1. [english](/english): Sciftan meant to put in order and also to divide.
2. The [limit](/limit) is 31 places, and of a larger [number](/number) only what a division by 32 leaves over counts.
3. A [signed](/signed) integer can fill the gap with its first [bit](/bit), but the code here always fills it with zeros.
4. The [spec](/spec) of WGSL refuses a [program](/program) that already says a shift by 32, so the facet takes this number only during a run.

[code](/code)  
```rust
atom! {
    facet: (a: u32, b: u32) -> u32,
    rust: a.wrapping_shl(b),
    wasm: i32.shl,
    wgsl: a << b,
    case: 1, 33 => 2,
}
atom! {
    facet: (a: u32, b: u32) -> u32,
    rust: a.wrapping_shr(b),
    wasm: i32.shr_u,
    wgsl: a >> b,
    case: 2147483648, 33 => 1073741824,
}
```

Where others use the word:

1. [doc.rust-lang.org/std/primitive.u32.html](https://doc.rust-lang.org/std/primitive.u32.html) says “Panic-free bitwise shift-left; yields self << mask(rhs)”. Panic is the word of Rust for a program that stops itself. The mask keeps the last five bits of the number of places, which is what a division by 32 leaves over.
2. [www.w3.org/TR/WGSL/](https://www.w3.org/TR/WGSL/) says “Shift e1 left, inserting zero bits at the least significant positions”. The number of places counts modulo 32 here too. But if it stands in the text as a constant of 32 or more, the shader is refused before it runs, so a constant lies outside of the facet.
3. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “Return the result of shifting i1 left by k bits”. One line before, the spec defines k as the second number modulo 32. So a shift by 33 moves the bits by one place.
