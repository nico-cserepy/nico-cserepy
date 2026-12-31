↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [symbol](/symbol)  
↑ [instruction](/instruction)  
**rotation**  
↓ Latin rota

A rotation is an [instruction](/instruction) that moves the bits of an integer in a circle, so what falls out comes in on the other side.

1. [latin](/latin): Rota meant a wheel, and rotare meant to turn like one.
2. It is one [shift](/shift) to each side and a [disjunction](/disjunction) that joins the two halves.
3. The [spec](/spec) of WGSL has no such [instruction](/instruction), so the code there is built from the ones before.
4. A [step](/step) back by the same number of places gives the first [integer](/integer) again, because no bit is lost.

[code](/code)  
```rust
atom! {
    facet: (a: u32, b: u32) -> u32,
    rust: a.rotate_left(b),
    wasm: i32.rotl,
    wgsl: (a << b) | (a >> (32 - b)),
    case: 2147483649, 1 => 3,
}
```

Where others use the word:

1. [doc.rust-lang.org/std/primitive.u32.html](https://doc.rust-lang.org/std/primitive.u32.html) says “a rotation by the number of bits in self returns the input value unchanged”. This is the full turn of the wheel. For a shift a full turn needs a rule of its own, and here it follows from what the word means.
2. [en.wikipedia.org/wiki/Circular_shift](https://en.wikipedia.org/wiki/Circular_shift) says “a bitwise rotation, also known as a circular shift, is a bitwise operation that shifts all bits of its operand”. The article adds that many languages have no sign for it, although nearly all processors have the instruction. WGSL is one of these languages.
