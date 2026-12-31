↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [word](/word)  
↑ [number](/number)  
**hash**  
↓ French hacher

A hash is a [number](/number) that a fixed rule calculates from a content so that the same content always has the same number.

1. french: Hacher meant to chop up, and a hash was a stew of small pieces of meat before it was a number.
2. It is a [name](/name) that no [principal](/principal) has to choose, because the content alone decides it.
3. Two hashes that are the [same](/same) are no [proof](/proof) that the contents are, but for SHA-256 nobody has found a counterexample.
4. Each 64 bytes of a content change the [number](/number) in 64 steps, and each [step](/step) uses the seven small functions below.
5. SHA-256 needs only six kinds of [instruction](/instruction), from the addition to the [rotation](/rotation), and nothing else that calculates.
6. A [processor](/processor) for graphics calculates a whole [row](/row) of them at once, because no content waits for another.

[code](/code)  
```rust
fn turn(x: u32, n: u32) -> u32 { return ((x >> n) | (x << (32 - n))); }
fn choice(x: u32, y: u32, z: u32) -> u32 { return (z ^ (x & (y ^ z))); }
fn majority(x: u32, y: u32, z: u32) -> u32 { return ((x & y) | (z & (x | y))); }
fn early(x: u32) -> u32 { return (turn(x, 7) ^ turn(x, 18) ^ (x >> 3)); }
fn late(x: u32) -> u32 { return (turn(x, 17) ^ turn(x, 19) ^ (x >> 10)); }
fn upper(x: u32) -> u32 { return (turn(x, 2) ^ turn(x, 13) ^ turn(x, 22)); }
fn lower(x: u32) -> u32 { return (turn(x, 6) ^ turn(x, 11) ^ turn(x, 25)); }
```

Where others use it together with another word: [definition/hash](/definition/hash)
